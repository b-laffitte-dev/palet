//! Division Repository - Database operations for departmental divisions
//!
//! A division (D1, D2, D3…) belongs to a league (`league_id` → `leagues`)
//! and a season. Divisions are dynamic: the federal space creates/deletes
//! them, and the home page renders one tab per division.

use async_trait::async_trait;
use palet_shared::{CreateDivisionRequest, Division, UpdateDivisionRequest};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;

// ============================================
// DIVISION REPOSITORY TRAIT (Interface)
// ============================================

/// Trait defining the interface for division repository operations
#[async_trait]
pub trait DivisionRepository {
    async fn create_division(
        &self,
        request: CreateDivisionRequest,
    ) -> Result<Division, DatabaseError>;
    async fn get_division(&self, id: Uuid) -> Result<Option<Division>, DatabaseError>;
    /// List divisions, optionally filtered by league, ordered by position.
    async fn get_divisions(&self, league_id: Option<Uuid>) -> Result<Vec<Division>, DatabaseError>;
    async fn update_division(
        &self,
        id: Uuid,
        request: UpdateDivisionRequest,
    ) -> Result<Option<Division>, DatabaseError>;
    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError>;
}

// ============================================
// POSTGRES DIVISION REPOSITORY (Implementation)
// ============================================

/// PostgreSQL implementation of DivisionRepository
#[derive(Clone)]
pub struct PostgresDivisionRepository {
    pool: Arc<PgPool>,
}

impl PostgresDivisionRepository {
    /// Create a new PostgresDivisionRepository
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    fn row_to_division(row: sqlx::postgres::PgRow) -> Division {
        Division {
            id: row.get("id"),
            name: row.get("name"),
            league_id: row.get("league_id"),
            season: row.get("season"),
            position: row.get("position"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

#[async_trait]
impl DivisionRepository for PostgresDivisionRepository {
    async fn create_division(
        &self,
        request: CreateDivisionRequest,
    ) -> Result<Division, DatabaseError> {
        let (name, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let league_id = request.league_id;

        // New divisions are appended after the existing ones of the league+season.
        let position: i32 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position), 0) + 1 FROM divisions WHERE league_id = $1 AND season = $2",
        )
        .bind(league_id)
        .bind(&season)
        .fetch_one(&*self.pool)
        .await?;

        let now = OffsetDateTime::now_utc();
        let row = sqlx::query(
            r#"
            INSERT INTO divisions (id, name, league_id, season, position, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&name)
        .bind(league_id)
        .bind(&season)
        .bind(position)
        .bind(now)
        .bind(now)
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
                DatabaseError::ValidationError(format!(
                    "La division {name} existe déjà pour cette ligue (saison {season})"
                ))
            }
            other => DatabaseError::from(other),
        })?;

        Ok(Self::row_to_division(row))
    }

    async fn get_division(&self, id: Uuid) -> Result<Option<Division>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM divisions WHERE id = $1")
            .bind(id)
            .fetch_optional(&*self.pool)
            .await?;

        Ok(row.map(Self::row_to_division))
    }

    async fn get_divisions(&self, league_id: Option<Uuid>) -> Result<Vec<Division>, DatabaseError> {
        let rows =
            match league_id {
                Some(league_id) => sqlx::query(
                    "SELECT * FROM divisions WHERE league_id = $1 ORDER BY position ASC, name ASC",
                )
                .bind(league_id)
                .fetch_all(&*self.pool)
                .await?,
                None => {
                    // Tri par nom de ligue (jointure) puis position : les onglets
                    // de la home sont groupés par ligue.
                    sqlx::query(
                        r#"SELECT d.* FROM divisions d
                       JOIN leagues l ON l.id = d.league_id
                       ORDER BY l.name ASC, d.position ASC, d.name ASC"#,
                    )
                    .fetch_all(&*self.pool)
                    .await?
                }
            };

        Ok(rows.into_iter().map(Self::row_to_division).collect())
    }

    async fn update_division(
        &self,
        id: Uuid,
        request: UpdateDivisionRequest,
    ) -> Result<Option<Division>, DatabaseError> {
        let (name, league_id, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let row = sqlx::query(
            r#"UPDATE divisions SET
                 name = COALESCE($2, name),
                 league_id = COALESCE($3, league_id),
                 season = COALESCE($4, season),
                 updated_at = $5
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(league_id)
        .bind(season)
        .bind(OffsetDateTime::now_utc())
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
                DatabaseError::ValidationError(
                    "Cette division existe déjà pour cette ligue et cette saison".to_string(),
                )
            }
            other => DatabaseError::from(other),
        })?;

        Ok(row.map(Self::row_to_division))
    }

    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let row = sqlx::query("DELETE FROM divisions WHERE id = $1 RETURNING id")
            .bind(id)
            .fetch_optional(&*self.pool)
            .await?;

        Ok(row.is_some())
    }
}

#[cfg(test)]
mod tests;
