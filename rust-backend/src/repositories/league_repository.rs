//! League Repository — CRUD des ligues (table `leagues`).
//!
//! Une ligue (départementale, ex. « Deux-Sèvres ») est rattachée à une
//! fédération (`federation_id`, NULL possible comme `clubs.federation_id`)
//! et porte les divisions, clubs et championnats via `league_id`.
//! Hiérarchie : Fédération → Ligue → Division (migration 0018).
//!
//! Lecture exposée publiquement (`GET /leagues`) pour résoudre les noms de
//! ligues dans le frontend ; CRUD réservé au super admin (`/admin/leagues`).

use async_trait::async_trait;
use palet_shared::{CreateLeagueRequest, League, UpdateLeagueRequest};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;

// ============================================
// LEAGUE REPOSITORY TRAIT (Interface)
// ============================================

#[async_trait]
pub trait LeagueRepository: Send + Sync {
    async fn create_league(&self, request: CreateLeagueRequest) -> Result<League, DatabaseError>;
    async fn get_league(&self, id: Uuid) -> Result<Option<League>, DatabaseError>;
    async fn get_leagues(&self) -> Result<Vec<League>, DatabaseError>;
    async fn update_league(
        &self,
        id: Uuid,
        request: UpdateLeagueRequest,
    ) -> Result<Option<League>, DatabaseError>;
    async fn delete_league(&self, id: Uuid) -> Result<bool, DatabaseError>;
}

// ============================================
// POSTGRES LEAGUE REPOSITORY (Implementation)
// ============================================

#[derive(Clone)]
pub struct PostgresLeagueRepository {
    pool: Arc<PgPool>,
}

impl PostgresLeagueRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    fn row_to_league(row: sqlx::postgres::PgRow) -> League {
        League {
            id: row.get("id"),
            name: row.get("name"),
            federation_id: row.get("federation_id"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

#[async_trait]
impl LeagueRepository for PostgresLeagueRepository {
    async fn create_league(&self, request: CreateLeagueRequest) -> Result<League, DatabaseError> {
        let name = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let now = OffsetDateTime::now_utc();
        let row = sqlx::query(
            r#"INSERT INTO leagues (id, name, federation_id, created_at, updated_at)
               VALUES ($1, $2, $3, $4, $5) RETURNING *"#,
        )
        .bind(Uuid::new_v4())
        .bind(&name)
        .bind(Some(request.federation_id))
        .bind(now)
        .bind(now)
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
                DatabaseError::ValidationError(format!(
                    "La ligue {name} existe déjà pour cette fédération"
                ))
            }
            other => DatabaseError::from(other),
        })?;
        Ok(Self::row_to_league(row))
    }

    async fn get_league(&self, id: Uuid) -> Result<Option<League>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM leagues WHERE id = $1")
            .bind(id)
            .fetch_optional(&*self.pool)
            .await?;
        Ok(row.map(Self::row_to_league))
    }

    async fn get_leagues(&self) -> Result<Vec<League>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM leagues ORDER BY name")
            .fetch_all(&*self.pool)
            .await?;
        Ok(rows.into_iter().map(Self::row_to_league).collect())
    }

    async fn update_league(
        &self,
        id: Uuid,
        request: UpdateLeagueRequest,
    ) -> Result<Option<League>, DatabaseError> {
        let name = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let has_federation_update = request.federation_id.is_some();
        let federation_id = match request.federation_id {
            Some(Some(id)) => Some(id),
            Some(None) => None,
            None => None,
        };
        let row = sqlx::query(
            r#"UPDATE leagues SET
                 name = COALESCE($2, name),
                 federation_id = CASE WHEN $3 THEN $4 ELSE federation_id END,
                 updated_at = $5
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(has_federation_update)
        .bind(federation_id)
        .bind(OffsetDateTime::now_utc())
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
                DatabaseError::ValidationError(
                    "Cette ligue existe déjà pour cette fédération".to_string(),
                )
            }
            other => DatabaseError::from(other),
        })?;
        Ok(row.map(Self::row_to_league))
    }

    async fn delete_league(&self, id: Uuid) -> Result<bool, DatabaseError> {
        // divisions/clubs/championnats.league_id sont NOT NULL sans
        // ON DELETE : la suppression d'une ligue référencée est bloquée
        // par la FK -> 409 Conflict (23503, issue #51).
        let result = sqlx::query("DELETE FROM leagues WHERE id = $1")
            .bind(id)
            .execute(&*self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
