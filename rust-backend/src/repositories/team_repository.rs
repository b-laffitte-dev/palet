//! Team Repository - Database operations for teams
//!
//! This module provides the database operations for managing teams.

use crate::repositories::enum_conv::{enum_from_db_string, enum_to_db_string};
use async_trait::async_trait;
use palet_shared::{Team, TeamMember, TeamMemberRole, TeamMemberWithPlayer, TeamStats, TeamStatus};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;

// ============================================
// TEAM REPOSITORY TRAIT (Interface)
// ============================================

/// Trait defining the interface for team repository operations
#[async_trait]
pub trait TeamRepository {
    // CRUD Operations
    async fn create_team(
        &self,
        name: String,
        club_id: Uuid,
        division_id: Option<Uuid>,
        captain_id: Option<Uuid>,
    ) -> Result<Team, DatabaseError>;
    async fn get_team(&self, team_id: Uuid) -> Result<Option<Team>, DatabaseError>;
    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError>;
    async fn update_team(
        &self,
        team_id: Uuid,
        name: Option<String>,
        division_id: Option<Option<Uuid>>,
        captain_id: Option<Uuid>,
        stats: Option<TeamStats>,
        status: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError>;
    async fn delete_team(&self, team_id: Uuid) -> Result<bool, DatabaseError>;

    // Query Operations
    async fn get_teams_by_club(&self, club_id: Uuid) -> Result<Vec<Team>, DatabaseError>;
    async fn get_teams_by_division(&self, division_id: Uuid) -> Result<Vec<Team>, DatabaseError>;
    async fn get_teams_by_status(&self, status: TeamStatus) -> Result<Vec<Team>, DatabaseError>;
    async fn get_teams_by_captain(&self, captain_id: Uuid) -> Result<Vec<Team>, DatabaseError>;

    // Search Operations
    async fn search_teams(&self, query: String) -> Result<Vec<Team>, DatabaseError>;

    // Effectif (table team_players)
    async fn add_player_to_team(
        &self,
        team_id: Uuid,
        player_id: Uuid,
        role: TeamMemberRole,
        position: Option<String>,
    ) -> Result<TeamMember, DatabaseError>;
    async fn remove_player_from_team(
        &self,
        team_id: Uuid,
        player_id: Uuid,
    ) -> Result<bool, DatabaseError>;
    async fn get_team_members(
        &self,
        team_id: Uuid,
    ) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError>;

    /// Équipes auxquelles appartient un joueur (table team_players).
    async fn get_teams_of_player(&self, player_id: Uuid) -> Result<Vec<Team>, DatabaseError>;
}

// ============================================
// POSTGRES TEAM REPOSITORY (Implementation)
// ============================================

/// PostgreSQL implementation of TeamRepository
#[derive(Clone)]
pub struct PostgresTeamRepository {
    pool: Arc<PgPool>,
}

impl PostgresTeamRepository {
    /// Create a new PostgresTeamRepository
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    // Helper function to convert database row to Team
    async fn row_to_team(row: sqlx::postgres::PgRow) -> Result<Team, DatabaseError> {
        let id: Uuid = row.get("id");
        let name: String = row.get("name");
        let club_id: Uuid = row.get("club_id");
        let division_id: Option<Uuid> = row.get("division_id");
        let captain_id: Option<Uuid> = row.get("captain_id");
        let logo: Option<String> = row.get("logo");

        // Parse stats JSON
        let stats_json: serde_json::Value = row.get("stats");
        let stats: TeamStats = serde_json::from_value(stats_json).unwrap_or_default();

        let status_str: String = row.get("status");
        let status: TeamStatus = enum_from_db_string(&status_str)?;
        let created_at: time::OffsetDateTime = row.get("created_at");
        let updated_at: time::OffsetDateTime = row.get("updated_at");

        Ok(Team {
            id,
            name,
            club_id,
            division_id,
            captain_id,
            logo,
            stats,
            status,
            created_at,
            updated_at,
        })
    }
}

#[async_trait]
impl TeamRepository for PostgresTeamRepository {
    async fn create_team(
        &self,
        name: String,
        club_id: Uuid,
        division_id: Option<Uuid>,
        captain_id: Option<Uuid>,
    ) -> Result<Team, DatabaseError> {
        let team = Team {
            id: Uuid::new_v4(),
            name,
            club_id,
            division_id,
            captain_id,
            logo: None,
            stats: TeamStats::default(),
            status: TeamStatus::Active,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        // Insert into database
        let query = r#"
            INSERT INTO teams (
                id, name, club_id, division_id, captain_id, logo, stats, status, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10
            )
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(team.id)
            .bind(&team.name)
            .bind(team.club_id)
            .bind(team.division_id)
            .bind(team.captain_id)
            .bind(team.logo)
            .bind(sqlx::types::Json(team.stats))
            .bind(enum_to_db_string(&team.status))
            .bind(team.created_at)
            .bind(team.updated_at)
            .fetch_one(&*self.pool)
            .await?;

        Self::row_to_team(row).await
    }

    async fn get_team(&self, team_id: Uuid) -> Result<Option<Team>, DatabaseError> {
        let query = "SELECT * FROM teams WHERE id = $1";
        let row = sqlx::query(query)
            .bind(team_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Ok(Some(Self::row_to_team(row).await?)),
            None => Ok(None),
        }
    }

    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError> {
        let query = "SELECT * FROM teams ORDER BY name";
        let rows = sqlx::query(query).fetch_all(&*self.pool).await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn update_team(
        &self,
        team_id: Uuid,
        name: Option<String>,
        division_id: Option<Option<Uuid>>,
        captain_id: Option<Uuid>,
        stats: Option<TeamStats>,
        status: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError> {
        // Check if team exists
        let Some(mut team) = self.get_team(team_id).await? else {
            return Ok(None);
        };

        // Update fields
        if let Some(name) = name {
            team.name = name;
        }
        if let Some(div_id) = division_id {
            team.division_id = div_id;
        }
        if let Some(captain_id) = captain_id {
            team.captain_id = Some(captain_id);
        }
        if let Some(stats) = stats {
            team.stats = stats;
        }
        if let Some(status) = status {
            team.status = status;
        }

        team.updated_at = OffsetDateTime::now_utc();

        // Update in database (`division_id` : CASE pour permettre NULL).
        let has_division_update = division_id.is_some();
        let query = r#"
            UPDATE teams SET
                name = COALESCE($1, name),
                division_id = CASE WHEN $2 THEN $3 ELSE division_id END,
                captain_id = COALESCE($4, captain_id),
                stats = COALESCE($5, stats),
                status = COALESCE($6, status),
                updated_at = $7
            WHERE id = $8
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(team.name)
            .bind(has_division_update)
            .bind(team.division_id)
            .bind(team.captain_id)
            .bind(sqlx::types::Json(team.stats))
            .bind(enum_to_db_string(&team.status))
            .bind(team.updated_at)
            .bind(team_id)
            .fetch_one(&*self.pool)
            .await?;

        Ok(Some(Self::row_to_team(row).await?))
    }

    async fn delete_team(&self, team_id: Uuid) -> Result<bool, DatabaseError> {
        let query = "DELETE FROM teams WHERE id = $1";
        let result = sqlx::query(query)
            .bind(team_id)
            .execute(&*self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_teams_by_club(&self, club_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        let query = "SELECT * FROM teams WHERE club_id = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(club_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn get_teams_by_division(&self, division_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        let query = "SELECT * FROM teams WHERE division_id = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(division_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn get_teams_by_status(&self, status: TeamStatus) -> Result<Vec<Team>, DatabaseError> {
        let query = "SELECT * FROM teams WHERE status = $1::text ORDER BY name";
        let rows = sqlx::query(query)
            .bind(enum_to_db_string(&status))
            .fetch_all(&*self.pool)
            .await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn get_teams_by_captain(&self, captain_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        let query = "SELECT * FROM teams WHERE captain_id = $1 ORDER BY name";
        let rows = sqlx::query(query)
            .bind(captain_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn search_teams(&self, query: String) -> Result<Vec<Team>, DatabaseError> {
        let search_pattern = format!("%{}%", query);
        let sql_query = "SELECT * FROM teams WHERE name ILIKE $1 ORDER BY name";
        let rows = sqlx::query(sql_query)
            .bind(search_pattern)
            .fetch_all(&*self.pool)
            .await?;

        let mut teams = Vec::new();
        for row in rows {
            teams.push(Self::row_to_team(row).await?);
        }
        Ok(teams)
    }

    async fn add_player_to_team(
        &self,
        team_id: Uuid,
        player_id: Uuid,
        role: TeamMemberRole,
        position: Option<String>,
    ) -> Result<TeamMember, DatabaseError> {
        // Issue #40 : le joueur doit exister (sinon la FK player_id remonte
        // une erreur 500) -> 404 explicite ; un doublon -> 409 Conflict au lieu
        // d'un upsert silencieux.
        let player_exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM players WHERE id = $1)")
                .bind(player_id)
                .fetch_one(&*self.pool)
                .await?;
        if !player_exists {
            return Err(DatabaseError::NotFound(format!(
                "Joueur introuvable : {player_id}"
            )));
        }

        let now = OffsetDateTime::now_utc();
        let row = sqlx::query(
            r#"
            INSERT INTO team_players (team_id, player_id, role, position, joined_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (team_id, player_id) DO NOTHING
            RETURNING *
            "#,
        )
        .bind(team_id)
        .bind(player_id)
        .bind(enum_to_db_string(&role))
        .bind(&position)
        .bind(now)
        .fetch_optional(&*self.pool)
        .await?;

        let Some(row) = row else {
            return Err(DatabaseError::Conflict(
                "Ce joueur fait déjà partie de l'effectif de cette équipe".to_string(),
            ));
        };

        if role == TeamMemberRole::Captain {
            sqlx::query("UPDATE teams SET captain_id = $1, updated_at = $2 WHERE id = $3")
                .bind(player_id)
                .bind(now)
                .bind(team_id)
                .execute(&*self.pool)
                .await?;
        }

        let member = TeamMember {
            team_id: row.get("team_id"),
            player_id: row.get("player_id"),
            role: enum_from_db_string(&row.get::<String, _>("role"))?,
            position: row.get("position"),
            joined_at: row.get("joined_at"),
        };
        Ok(member)
    }

    async fn remove_player_from_team(
        &self,
        team_id: Uuid,
        player_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        let result = sqlx::query("DELETE FROM team_players WHERE team_id = $1 AND player_id = $2")
            .bind(team_id)
            .bind(player_id)
            .execute(&*self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn get_team_members(
        &self,
        team_id: Uuid,
    ) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError> {
        let rows = sqlx::query(
            r#"
            SELECT tp.team_id, tp.player_id, tp.role, tp.position, tp.joined_at, p.*
            FROM team_players tp
            JOIN players p ON p.id = tp.player_id
            WHERE tp.team_id = $1
            ORDER BY tp.role DESC, p.last_name, p.first_name
            "#,
        )
        .bind(team_id)
        .fetch_all(&*self.pool)
        .await?;

        let mut members = Vec::new();
        for row in rows {
            members.push(TeamMemberWithPlayer {
                team_id: row.get("team_id"),
                player_id: row.get("player_id"),
                role: enum_from_db_string(&row.get::<String, _>("role"))?,
                position: row.get("position"),
                joined_at: row.get("joined_at"),
                player:
                    crate::repositories::player_repository::PostgresPlayerRepository::row_to_player(
                        row,
                    )
                    .await?,
            });
        }
        Ok(members)
    }

    async fn get_teams_of_player(&self, player_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        let rows = sqlx::query(
            r#"
            SELECT t.* FROM teams t
            JOIN team_players tp ON tp.team_id = t.id
            WHERE tp.player_id = $1
            ORDER BY t.name
            "#,
        )
        .bind(player_id)
        .fetch_all(&*self.pool)
        .await?;
        let mut teams = Vec::new();
        for row in rows {
            teams.push(PostgresTeamRepository::row_to_team(row).await?);
        }
        Ok(teams)
    }
}

// ============================================
// MOCK TEAM REPOSITORY (For Testing)
// ============================================

/// Mock implementation of TeamRepository for testing
#[derive(Clone, Default)]
#[cfg(test)]
pub struct MockTeamRepository {
    pub teams: std::sync::Arc<std::sync::Mutex<Vec<Team>>>,
    pub should_fail: bool,
}

#[cfg(test)]
impl MockTeamRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_teams(teams: Vec<Team>) -> Self {
        Self {
            teams: std::sync::Arc::new(std::sync::Mutex::new(teams)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_team(&mut self, team: Team) {
        self.teams.lock().unwrap().push(team);
    }
}

#[async_trait]
#[cfg(test)]
impl TeamRepository for MockTeamRepository {
    async fn create_team(
        &self,
        name: String,
        club_id: Uuid,
        division_id: Option<Uuid>,
        captain_id: Option<Uuid>,
    ) -> Result<Team, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let team = Team {
            id: Uuid::new_v4(),
            name,
            club_id,
            division_id,
            captain_id,
            logo: None,
            stats: TeamStats::default(),
            status: TeamStatus::Active,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        Ok(team)
    }

    async fn get_team(&self, team_id: Uuid) -> Result<Option<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id == team_id)
            .cloned())
    }

    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.teams.lock().unwrap().clone())
    }

    async fn update_team(
        &self,
        team_id: Uuid,
        name: Option<String>,
        division_id: Option<Option<Uuid>>,
        captain_id: Option<Uuid>,
        stats: Option<TeamStats>,
        status: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut teams = self.teams.lock().unwrap();
        if let Some(team) = teams.iter_mut().find(|t| t.id == team_id) {
            if let Some(name) = name {
                team.name = name;
            }
            if let Some(div_id) = division_id {
                team.division_id = div_id;
            }
            if let Some(captain_id) = captain_id {
                team.captain_id = Some(captain_id);
            }
            if let Some(stats) = stats {
                team.stats = stats;
            }
            if let Some(status) = status {
                team.status = status;
            }

            team.updated_at = OffsetDateTime::now_utc();

            Ok(Some(team.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_team(&self, team_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .teams
            .lock()
            .unwrap()
            .iter()
            .position(|t| t.id == team_id);
        Ok(index.is_some())
    }

    async fn get_teams_by_club(&self, club_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.club_id == club_id)
            .cloned()
            .collect())
    }

    async fn get_teams_by_division(&self, division_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.division_id == Some(division_id))
            .cloned()
            .collect())
    }

    async fn get_teams_by_status(&self, status: TeamStatus) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.status == status)
            .cloned()
            .collect())
    }

    async fn get_teams_by_captain(&self, captain_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.captain_id == Some(captain_id))
            .cloned()
            .collect())
    }

    async fn search_teams(&self, query: String) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.name.to_lowercase().contains(&query_lower))
            .cloned()
            .collect())
    }
    async fn add_player_to_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
        _role: TeamMemberRole,
        _position: Option<String>,
    ) -> Result<TeamMember, DatabaseError> {
        Err(DatabaseError::NotFound(
            "mock: effectif non géré".to_string(),
        ))
    }

    async fn remove_player_from_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        Ok(false)
    }

    async fn get_team_members(
        &self,
        _team_id: Uuid,
    ) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError> {
        Ok(Vec::new())
    }

    async fn get_teams_of_player(&self, _player_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        // ce mock interne ne gère pas les effectifs : aucune équipe
        Ok(Vec::new())
    }
}
