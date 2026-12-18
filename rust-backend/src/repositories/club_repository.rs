//! Club Repository - Database operations for clubs
//!
//! This module provides the database operations for managing clubs.

use async_trait::async_trait;
use palet_shared::{Club, ClubStatus, CreateClubRequest, UpdateClubRequest};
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
    async fn get_clubs_by_division(&self, division: String) -> Result<Vec<Club>, DatabaseError>;
    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError>;
    async fn get_clubs_by_federation(
        &self,
        federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError>;

    // Search Operations
    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError>;

    /// Recherche par code club (unicité, issue #45).
    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError>;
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

    // Helper function to convert database row to Club
    async fn row_to_club(row: sqlx::postgres::PgRow) -> Result<Club, sqlx::Error> {
        let id: Uuid = row.get("id");
        let name: String = row.get("name");
        let nickname: Option<String> = row.get("nickname");
        let code: String = row.get("code");
        let logo: Option<String> = row.get("logo");
        let address: Option<String> = row.get("address");
        let city: String = row.get("city");
        let postal_code: Option<String> = row.get("postal_code");
        let league: String = row.get("league");
        let division: String = row.get("division");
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
            division,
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
}

#[async_trait]
impl ClubRepository for PostgresClubRepository {
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError> {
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
            division: request.division,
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

        // Insert into database
        let query = r#"
            INSERT INTO clubs (
                id, name, nickname, code, logo, address, city, postal_code,
                league, division, federation_id, status, players_count, teams_count,
                contact_email, contact_phone, website, social, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8,
                $9, $10, $11, $12, $13, $14,
                $15, $16, $17, $18, $19, $20
            )
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(club.id)
            .bind(&club.name)
            .bind(club.nickname)
            .bind(&club.code)
            .bind(club.logo)
            .bind(club.address)
            .bind(&club.city)
            .bind(club.postal_code)
            .bind(&club.league)
            .bind(&club.division)
            .bind(club.federation_id)
            .bind(enum_to_db_string(&club.status))
            .bind(club.players_count)
            .bind(club.teams_count)
            .bind(club.contact_email)
            .bind(club.contact_phone)
            .bind(club.website)
            .bind(sqlx::types::Json(club.social))
            .bind(club.created_at)
            .bind(club.updated_at)
            .fetch_one(&*self.pool)
            .await?;

        Self::row_to_club(row).await.map_err(DatabaseError::from)
    }

    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError> {
        let query = "SELECT * FROM clubs WHERE id = $1";
        let row = sqlx::query(query)
            .bind(club_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Ok(Some(Self::row_to_club(row).await?)),
            None => Ok(None),
        }
    }

    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        let query = "SELECT * FROM clubs ORDER BY name";
        let rows = sqlx::query(query).fetch_all(&*self.pool).await?;

        let mut clubs = Vec::new();
        for row in rows {
            clubs.push(Self::row_to_club(row).await?);
        }
        Ok(clubs)
    }

    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        // Check if club exists
        let Some(mut club) = self.get_club(club_id).await? else {
            return Ok(None);
        };

        // Update fields from request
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
        if let Some(division) = request.division {
            club.division = division;
        }
        // `Some(Some(id))` rattache, `Some(None)` remet à NULL : on ne peut
        // pas utiliser COALESCE ici (il ignorerait la remise à NULL).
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

        // Update in database (`federation_id` : CASE pour permettre NULL).
        let has_federation_update = request.federation_id.is_some();
        let query = r#"
            UPDATE clubs SET
                name = COALESCE($1, name),
                nickname = COALESCE($2, nickname),
                code = COALESCE($3, code),
                city = COALESCE($4, city),
                postal_code = COALESCE($5, postal_code),
                league = COALESCE($6, league),
                division = COALESCE($7, division),
                federation_id = CASE WHEN $8 THEN $9 ELSE federation_id END,
                contact_email = COALESCE($10, contact_email),
                contact_phone = COALESCE($11, contact_phone),
                website = COALESCE($12, website),
                updated_at = $13
            WHERE id = $14
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(club.name)
            .bind(club.nickname)
            .bind(club.code)
            .bind(club.city)
            .bind(club.postal_code)
            .bind(club.league)
            .bind(club.division)
            .bind(has_federation_update)
            .bind(club.federation_id)
            .bind(club.contact_email)
            .bind(club.contact_phone)
            .bind(club.website)
            .bind(club.updated_at)
            .bind(club_id)
            .fetch_one(&*self.pool)
            .await?;

        Ok(Some(Self::row_to_club(row).await?))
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
        let query = "SELECT * FROM clubs WHERE league = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(league)
            .fetch_all(&*self.pool)
            .await?;

        let mut clubs = Vec::new();
        for row in rows {
            clubs.push(Self::row_to_club(row).await?);
        }
        Ok(clubs)
    }

    async fn get_clubs_by_division(&self, division: String) -> Result<Vec<Club>, DatabaseError> {
        let query = "SELECT * FROM clubs WHERE division = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(division)
            .fetch_all(&*self.pool)
            .await?;

        let mut clubs = Vec::new();
        for row in rows {
            clubs.push(Self::row_to_club(row).await?);
        }
        Ok(clubs)
    }

    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        let query = "SELECT * FROM clubs WHERE status = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(enum_to_db_string(&status))
            .fetch_all(&*self.pool)
            .await?;

        let mut clubs = Vec::new();
        for row in rows {
            clubs.push(Self::row_to_club(row).await?);
        }
        Ok(clubs)
    }

    async fn get_clubs_by_federation(
        &self,
        _federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError> {
        // For now, return all clubs (federation filtering not implemented)
        self.get_clubs().await
    }

    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError> {
        let search_pattern = format!("%{}%", query);
        let sql_query = r#"
            SELECT * FROM clubs
            WHERE name ILIKE $1 OR code ILIKE $1 OR city ILIKE $1
            ORDER BY name
        "#;
        let rows = sqlx::query(sql_query)
            .bind(search_pattern)
            .fetch_all(&*self.pool)
            .await?;

        let mut clubs = Vec::new();
        for row in rows {
            clubs.push(Self::row_to_club(row).await?);
        }
        Ok(clubs)
    }

    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM clubs WHERE code = $1")
            .bind(code)
            .fetch_optional(&*self.pool)
            .await?;
        match row {
            Some(row) => Ok(Some(Self::row_to_club(row).await?)),
            None => Ok(None),
        }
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
            division: request.division,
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
            if let Some(division) = request.division {
                club.division = division;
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

    async fn get_clubs_by_division(&self, division: String) -> Result<Vec<Club>, DatabaseError> {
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
            .filter(|c| c.division == division)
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
}
