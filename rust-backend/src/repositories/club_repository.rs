//! Club Repository - Database operations for clubs
//!
//! This module provides the database operations for managing clubs.
//! Since migration 0016, a club can be assigned to multiple divisions via
//! the `club_divisions` junction table, with one team per division.

use async_trait::async_trait;
use palet_shared::{
    Club, ClubDivision, ClubStatus, CreateClubRequest, Division, UpdateClubRequest,
};
use serde_json;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::enum_conv::{enum_from_db_string, enum_to_db_string};

// ============================================
// CLUB REPOSITORY TRAIT (Interface)
// ============================================

/// Trait defining the interface for club repository operations
#[async_trait]
pub trait ClubRepository {
    // CRUD Operations
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError>;
    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError>;
    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError>;
    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError>;
    async fn delete_club(&self, club_id: Uuid) -> Result<bool, DatabaseError>;

    // Query Operations
    async fn get_clubs_by_league(&self, league: String) -> Result<Vec<Club>, DatabaseError>;
    async fn get_clubs_by_division(&self, division_id: Uuid) -> Result<Vec<Club>, DatabaseError>;
    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError>;
    async fn get_clubs_by_federation(
        &self,
        federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError>;

    // Search Operations
    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError>;

    /// Recherche par code club (unicité, issue #45).
    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError>;

    // Club ↔ Division (table jonction club_divisions, migration 0016)

    /// Divisions d'un club (jointure club_divisions → divisions).
    async fn get_club_divisions(&self, club_id: Uuid) -> Result<Vec<Division>, DatabaseError>;

    /// Affecte une division à un club. Retourne false si déjà affecté.
    async fn add_division_to_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError>;

    /// Retire une division d'un club. Retourne false si non affecté.
    async fn remove_division_from_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError>;

    /// Affectations complètes d'un club (avec infos division jointes).
    async fn get_club_division_assignments(
        &self,
        club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError>;
}

// ============================================
// POSTGRES CLUB REPOSITORY (Implementation)
// ============================================

/// PostgreSQL implementation of ClubRepository
#[derive(Clone)]
pub struct PostgresClubRepository {
    pool: Arc<PgPool>,
}

impl PostgresClubRepository {
    /// Create a new PostgresClubRepository
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    /// Fetch divisions assigned to a club via the junction table.
    async fn fetch_divisions_for_club(&self, club_id: Uuid) -> Result<Vec<Division>, sqlx::Error> {
        let rows = sqlx::query(
            r#"
            SELECT d.id, d.name, d.league, d.season, d.position, d.created_at, d.updated_at
            FROM club_divisions cd
            JOIN divisions d ON d.id = cd.division_id
            WHERE cd.club_id = $1
            ORDER BY d.position ASC, d.name ASC
            "#,
        )
        .bind(club_id)
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| Division {
                id: row.get("id"),
                name: row.get("name"),
                league: row.get("league"),
                season: row.get("season"),
                position: row.get("position"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })
            .collect())
    }

    /// Fetch divisions for multiple clubs in one query (avoids N+1).
    async fn fetch_divisions_for_clubs(
        &self,
        club_ids: &[Uuid],
    ) -> Result<std::collections::HashMap<Uuid, Vec<Division>>, sqlx::Error> {
        if club_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let rows = sqlx::query(
            r#"
            SELECT cd.club_id, d.id, d.name, d.league, d.season, d.position, d.created_at, d.updated_at
            FROM club_divisions cd
            JOIN divisions d ON d.id = cd.division_id
            WHERE cd.club_id = ANY($1)
            ORDER BY d.position ASC, d.name ASC
            "#,
        )
        .bind(club_ids)
        .fetch_all(&*self.pool)
        .await?;

        let mut map: std::collections::HashMap<Uuid, Vec<Division>> =
            std::collections::HashMap::new();
        for row in rows {
            let club_id: Uuid = row.get("club_id");
            let division = Division {
                id: row.get("id"),
                name: row.get("name"),
                league: row.get("league"),
                season: row.get("season"),
                position: row.get("position"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };
            map.entry(club_id).or_default().push(division);
        }
        Ok(map)
    }

    // Helper function to convert database row to Club (without divisions —
    // use `row_to_club_with_divisions` or `attach_divisions` instead).
    fn row_to_club_base(row: &sqlx::postgres::PgRow) -> Result<Club, sqlx::Error> {
        let id: Uuid = row.get("id");
        let name: String = row.get("name");
        let nickname: Option<String> = row.get("nickname");
        let code: String = row.get("code");
        let logo: Option<String> = row.get("logo");
        let address: Option<String> = row.get("address");
        let city: String = row.get("city");
        let postal_code: Option<String> = row.get("postal_code");
        let league: String = row.get("league");
        let federation_id: Option<Uuid> = row.get("federation_id");
        let status_str: String = row.get("status");
        let status: ClubStatus = enum_from_db_string(&status_str).unwrap_or(ClubStatus::Active);
        let players_count: i32 = row.get("players_count");
        let teams_count: i32 = row.get("teams_count");
        let contact_email: Option<String> = row.get("contact_email");
        let contact_phone: Option<String> = row.get("contact_phone");
        let website: Option<String> = row.get("website");

        // Parse social links
        let social_json: serde_json::Value = row.get("social");
        let social: palet_shared::SocialLinks =
            serde_json::from_value(social_json).unwrap_or(palet_shared::SocialLinks {
                facebook: None,
                twitter: None,
                instagram: None,
            });

        let created_at: time::OffsetDateTime = row.get("created_at");
        let updated_at: time::OffsetDateTime = row.get("updated_at");

        Ok(Club {
            id,
            name,
            nickname,
            code,
            logo,
            address,
            city,
            postal_code,
            league,
            divisions: Vec::new(),
            federation_id,
            status,
            players_count,
            teams_count,
            contact_email,
            contact_phone,
            website,
            social,
            created_at,
            updated_at,
        })
    }

    /// Convert a row to a Club and attach its divisions.
    async fn row_to_club(&self, row: sqlx::postgres::PgRow) -> Result<Club, DatabaseError> {
        let mut club = Self::row_to_club_base(&row)?;
        club.divisions = self
            .fetch_divisions_for_club(club.id)
            .await
            .map_err(DatabaseError::from)?;
        Ok(club)
    }

    /// Convert rows to Clubs and attach divisions in batch (one extra query).
    async fn rows_to_clubs(
        &self,
        rows: Vec<sqlx::postgres::PgRow>,
    ) -> Result<Vec<Club>, DatabaseError> {
        let mut clubs: Vec<Club> = rows
            .iter()
            .map(Self::row_to_club_base)
            .collect::<Result<_, _>>()?;
        let ids: Vec<Uuid> = clubs.iter().map(|c| c.id).collect();
        let mut div_map = self
            .fetch_divisions_for_clubs(&ids)
            .await
            .map_err(DatabaseError::from)?;
        for club in &mut clubs {
            club.divisions = div_map.remove(&club.id).unwrap_or_default();
        }
        Ok(clubs)
    }

    /// Replace all division assignments of a club with the given list.
    async fn sync_club_divisions(
        &self,
        club_id: Uuid,
        division_ids: &[Uuid],
    ) -> Result<(), DatabaseError> {
        // Delete removed assignments
        sqlx::query(
            "DELETE FROM club_divisions WHERE club_id = $1 AND NOT (division_id = ANY($2))",
        )
        .bind(club_id)
        .bind(division_ids)
        .execute(&*self.pool)
        .await?;
        // Insert new assignments (ON CONFLICT DO NOTHING for idempotence)
        for div_id in division_ids {
            sqlx::query(
                "INSERT INTO club_divisions (club_id, division_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(club_id)
            .bind(div_id)
            .execute(&*self.pool)
            .await?;
        }
        Ok(())
    }
}

#[async_trait]
impl ClubRepository for PostgresClubRepository {
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError> {
        let club_id = Uuid::new_v4();
        let now = OffsetDateTime::now_utc();

        let query = r#"
            INSERT INTO clubs (
                id, name, nickname, code, logo, address, city, postal_code,
                league, division, federation_id, status, players_count, teams_count,
                contact_email, contact_phone, website, social, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8,
                $9, NULL, $10, $11, $12, $13,
                $14, $15, $16, $17, $18, $19
            )
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(club_id)
            .bind(&request.name)
            .bind(&request.nickname)
            .bind(&request.code)
            .bind(Option::<String>::None)
            .bind(Option::<String>::None)
            .bind(&request.city)
            .bind(&request.postal_code)
            .bind(&request.league)
            .bind(Some(request.federation_id))
            .bind(enum_to_db_string(&ClubStatus::Active))
            .bind(0i32)
            .bind(0i32)
            .bind(&request.contact_email)
            .bind(&request.contact_phone)
            .bind(&request.website)
            .bind(sqlx::types::Json(palet_shared::SocialLinks {
                facebook: None,
                twitter: None,
                instagram: None,
            }))
            .bind(now)
            .bind(now)
            .fetch_one(&*self.pool)
            .await?;

        // Insert division assignments
        self.sync_club_divisions(club_id, &request.division_ids)
            .await?;

        self.row_to_club(row).await
    }

    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM clubs WHERE id = $1")
            .bind(club_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Ok(Some(self.row_to_club(row).await?)),
            None => Ok(None),
        }
    }

    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM clubs ORDER BY name")
            .fetch_all(&*self.pool)
            .await?;
        self.rows_to_clubs(rows).await
    }

    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        // Check if club exists
        let Some(existing) = self.get_club(club_id).await? else {
            return Ok(None);
        };

        let has_federation_update = request.federation_id.is_some();
        let federation_id = match request.federation_id {
            Some(Some(id)) => Some(id),
            Some(None) => None,
            None => existing.federation_id,
        };

        let query = r#"
            UPDATE clubs SET
                name = COALESCE($1, name),
                nickname = COALESCE($2, nickname),
                code = COALESCE($3, code),
                city = COALESCE($4, city),
                postal_code = COALESCE($5, postal_code),
                league = COALESCE($6, league),
                federation_id = CASE WHEN $7 THEN $8 ELSE federation_id END,
                contact_email = COALESCE($9, contact_email),
                contact_phone = COALESCE($10, contact_phone),
                website = COALESCE($11, website),
                updated_at = $12
            WHERE id = $13
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(request.name)
            .bind(request.nickname)
            .bind(request.code)
            .bind(request.city)
            .bind(request.postal_code)
            .bind(request.league)
            .bind(has_federation_update)
            .bind(federation_id)
            .bind(request.contact_email)
            .bind(request.contact_phone)
            .bind(request.website)
            .bind(OffsetDateTime::now_utc())
            .bind(club_id)
            .fetch_one(&*self.pool)
            .await?;

        // Sync divisions if provided
        if let Some(division_ids) = &request.division_ids {
            self.sync_club_divisions(club_id, division_ids).await?;
        }

        Ok(Some(self.row_to_club(row).await?))
    }

    async fn delete_club(&self, club_id: Uuid) -> Result<bool, DatabaseError> {
        let query = "DELETE FROM clubs WHERE id = $1";
        let result = sqlx::query(query)
            .bind(club_id)
            .execute(&*self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_clubs_by_league(&self, league: String) -> Result<Vec<Club>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM clubs WHERE league = $1 ORDER BY name")
            .bind(league)
            .fetch_all(&*self.pool)
            .await?;
        self.rows_to_clubs(rows).await
    }

    async fn get_clubs_by_division(&self, division_id: Uuid) -> Result<Vec<Club>, DatabaseError> {
        let rows = sqlx::query(
            r#"
            SELECT c.* FROM clubs c
            JOIN club_divisions cd ON cd.club_id = c.id
            WHERE cd.division_id = $1
            ORDER BY c.name
            "#,
        )
        .bind(division_id)
        .fetch_all(&*self.pool)
        .await?;
        self.rows_to_clubs(rows).await
    }

    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM clubs WHERE status = $1 ORDER BY name")
            .bind(enum_to_db_string(&status))
            .fetch_all(&*self.pool)
            .await?;
        self.rows_to_clubs(rows).await
    }

    async fn get_clubs_by_federation(
        &self,
        federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM clubs WHERE federation_id = $1 ORDER BY name")
            .bind(federation_id)
            .fetch_all(&*self.pool)
            .await?;
        self.rows_to_clubs(rows).await
    }

    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError> {
        let search_pattern = format!("%{}%", query);
        let rows = sqlx::query(
            r#"
            SELECT * FROM clubs
            WHERE name ILIKE $1 OR code ILIKE $1 OR city ILIKE $1
            ORDER BY name
            "#,
        )
        .bind(search_pattern)
        .fetch_all(&*self.pool)
        .await?;
        self.rows_to_clubs(rows).await
    }

    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM clubs WHERE code = $1")
            .bind(code)
            .fetch_optional(&*self.pool)
            .await?;
        match row {
            Some(row) => Ok(Some(self.row_to_club(row).await?)),
            None => Ok(None),
        }
    }

    async fn get_club_divisions(&self, club_id: Uuid) -> Result<Vec<Division>, DatabaseError> {
        self.fetch_divisions_for_club(club_id)
            .await
            .map_err(DatabaseError::from)
    }

    async fn add_division_to_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        // Verify club and division exist
        let club_exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM clubs WHERE id = $1)")
                .bind(club_id)
                .fetch_one(&*self.pool)
                .await?;
        if !club_exists {
            return Err(DatabaseError::NotFound(format!(
                "Club introuvable : {club_id}"
            )));
        }
        let division_exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM divisions WHERE id = $1)")
                .bind(division_id)
                .fetch_one(&*self.pool)
                .await?;
        if !division_exists {
            return Err(DatabaseError::NotFound(format!(
                "Division introuvable : {division_id}"
            )));
        }

        let result = sqlx::query(
            "INSERT INTO club_divisions (club_id, division_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(club_id)
        .bind(division_id)
        .execute(&*self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn remove_division_from_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        let result =
            sqlx::query("DELETE FROM club_divisions WHERE club_id = $1 AND division_id = $2")
                .bind(club_id)
                .bind(division_id)
                .execute(&*self.pool)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_club_division_assignments(
        &self,
        club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError> {
        let rows = sqlx::query(
            r#"
            SELECT cd.club_id, cd.created_at AS assigned_at,
                   d.id, d.name, d.league, d.season, d.position, d.created_at, d.updated_at
            FROM club_divisions cd
            JOIN divisions d ON d.id = cd.division_id
            WHERE cd.club_id = $1
            ORDER BY d.position ASC, d.name ASC
            "#,
        )
        .bind(club_id)
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| ClubDivision {
                club_id: row.get("club_id"),
                division: Division {
                    id: row.get("id"),
                    name: row.get("name"),
                    league: row.get("league"),
                    season: row.get("season"),
                    position: row.get("position"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                },
                created_at: row.get("assigned_at"),
            })
            .collect())
    }
}

// ============================================
// MOCK CLUB REPOSITORY (For Testing)
// ============================================

/// Mock implementation of ClubRepository for testing
#[derive(Clone, Default)]
#[cfg(test)]
pub struct MockClubRepository {
    pub clubs: std::sync::Arc<std::sync::Mutex<Vec<Club>>>,
    pub should_fail: bool,
}

#[cfg(test)]
impl MockClubRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_clubs(clubs: Vec<Club>) -> Self {
        Self {
            clubs: std::sync::Arc::new(std::sync::Mutex::new(clubs)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_club(&mut self, club: Club) {
        self.clubs.lock().unwrap().push(club);
    }
}

#[async_trait]
#[cfg(test)]
impl ClubRepository for MockClubRepository {
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let club = Club {
            id: Uuid::new_v4(),
            name: request.name,
            nickname: request.nickname,
            code: request.code,
            logo: None,
            address: None,
            city: request.city,
            postal_code: request.postal_code,
            league: request.league,
            divisions: Vec::new(),
            federation_id: Some(request.federation_id),
            status: ClubStatus::Active,
            players_count: 0,
            teams_count: 0,
            contact_email: request.contact_email,
            contact_phone: request.contact_phone,
            website: request.website,
            social: palet_shared::SocialLinks {
                facebook: None,
                twitter: None,
                instagram: None,
            },
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        Ok(club)
    }

    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .cloned())
    }

    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.clubs.lock().unwrap().clone())
    }

    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut clubs = self.clubs.lock().unwrap();
        if let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) {
            if let Some(name) = request.name {
                club.name = name;
            }
            if let Some(nickname) = request.nickname {
                club.nickname = Some(nickname);
            }
            if let Some(code) = request.code {
                club.code = code;
            }
            if let Some(city) = request.city {
                club.city = city;
            }
            if let Some(postal_code) = request.postal_code {
                club.postal_code = Some(postal_code);
            }
            if let Some(league) = request.league {
                club.league = league;
            }
            if let Some(federation_id) = request.federation_id {
                club.federation_id = federation_id;
            }
            if let Some(contact_email) = request.contact_email {
                club.contact_email = Some(contact_email);
            }
            if let Some(contact_phone) = request.contact_phone {
                club.contact_phone = Some(contact_phone);
            }
            if let Some(website) = request.website {
                club.website = Some(website);
            }

            club.updated_at = OffsetDateTime::now_utc();

            Ok(Some(club.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_club(&self, club_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .position(|c| c.id == club_id);
        Ok(index.is_some())
    }

    async fn get_clubs_by_league(&self, league: String) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.league == league)
            .cloned()
            .collect())
    }

    async fn get_clubs_by_division(&self, division_id: Uuid) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.divisions.iter().any(|d| d.id == division_id))
            .cloned()
            .collect())
    }

    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.status == status)
            .cloned()
            .collect())
    }

    async fn get_clubs_by_federation(
        &self,
        _federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.clubs.lock().unwrap().clone())
    }

    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.code == code)
            .cloned())
    }

    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| {
                c.name.to_lowercase().contains(&query_lower)
                    || c.code.to_lowercase().contains(&query_lower)
                    || c.city.to_lowercase().contains(&query_lower)
            })
            .cloned()
            .collect())
    }

    async fn get_club_divisions(&self, club_id: Uuid) -> Result<Vec<Division>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .map(|c| c.divisions.clone())
            .unwrap_or_default())
    }

    async fn add_division_to_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        let mut clubs = self.clubs.lock().unwrap();
        let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) else {
            return Err(DatabaseError::NotFound(format!(
                "Club introuvable : {club_id}"
            )));
        };
        if club.divisions.iter().any(|d| d.id == division_id) {
            return Ok(false);
        }
        club.divisions.push(Division {
            id: division_id,
            name: format!("D-{division_id}"),
            league: club.league.clone(),
            season: "2026-2027".to_string(),
            position: club.divisions.len() as i32 + 1,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        });
        Ok(true)
    }

    async fn remove_division_from_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        let mut clubs = self.clubs.lock().unwrap();
        let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) else {
            return Ok(false);
        };
        let before = club.divisions.len();
        club.divisions.retain(|d| d.id != division_id);
        Ok(club.divisions.len() != before)
    }

    async fn get_club_division_assignments(
        &self,
        club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .map(|c| {
                c.divisions
                    .iter()
                    .map(|d| ClubDivision {
                        club_id,
                        division: d.clone(),
                        created_at: OffsetDateTime::now_utc(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}
