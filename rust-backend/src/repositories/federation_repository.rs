//! Federation Repository — CRUD des fédérations (table `federations`) :
//! FNSMR nationale, commissions départementales (CVDP 85, CDSP 79…).
//!
//! Exposé uniquement dans l'espace super admin (`/admin/federations`) ;
//! les clubs y font référence via `clubs.federation_id`.

use async_trait::async_trait;
use palet_shared::{CreateFederationRequest, Federation, UpdateFederationRequest};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;

// ============================================
// FEDERATION REPOSITORY TRAIT (Interface)
// ============================================

#[async_trait]
pub trait FederationRepository: Send + Sync {
    async fn create_federation(
        &self,
        request: CreateFederationRequest,
    ) -> Result<Federation, DatabaseError>;
    async fn get_federation(&self, id: Uuid) -> Result<Option<Federation>, DatabaseError>;
    async fn get_federation_by_slug(&self, slug: &str)
        -> Result<Option<Federation>, DatabaseError>;
    async fn get_federations(&self) -> Result<Vec<Federation>, DatabaseError>;
    async fn update_federation(
        &self,
        id: Uuid,
        request: UpdateFederationRequest,
    ) -> Result<Option<Federation>, DatabaseError>;
    async fn delete_federation(&self, id: Uuid) -> Result<bool, DatabaseError>;
}

// ============================================
// POSTGRES FEDERATION REPOSITORY (Implementation)
// ============================================

#[derive(Clone)]
pub struct PostgresFederationRepository {
    pool: Arc<PgPool>,
}

impl PostgresFederationRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    fn row_to_federation(row: sqlx::postgres::PgRow) -> Federation {
        Federation {
            id: row.get("id"),
            name: row.get("name"),
            slug: row.get("slug"),
            description: row.get("description"),
            created_at: row.get("created_at"),
        }
    }
}

#[async_trait]
impl FederationRepository for PostgresFederationRepository {
    async fn create_federation(
        &self,
        request: CreateFederationRequest,
    ) -> Result<Federation, DatabaseError> {
        let (name, slug) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let row = sqlx::query(
            r#"INSERT INTO federations (id, name, slug, description, created_at)
               VALUES ($1, $2, $3, $4, $5) RETURNING *"#,
        )
        .bind(Uuid::new_v4())
        .bind(&name)
        .bind(&slug)
        .bind(&request.description)
        .bind(OffsetDateTime::now_utc())
        .fetch_one(&*self.pool)
        .await?;
        Ok(Self::row_to_federation(row))
    }

    async fn get_federation(&self, id: Uuid) -> Result<Option<Federation>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM federations WHERE id = $1")
            .bind(id)
            .fetch_optional(&*self.pool)
            .await?;
        Ok(row.map(Self::row_to_federation))
    }

    async fn get_federation_by_slug(
        &self,
        slug: &str,
    ) -> Result<Option<Federation>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM federations WHERE slug = $1")
            .bind(slug)
            .fetch_optional(&*self.pool)
            .await?;
        Ok(row.map(Self::row_to_federation))
    }

    async fn get_federations(&self) -> Result<Vec<Federation>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM federations ORDER BY name")
            .fetch_all(&*self.pool)
            .await?;
        Ok(rows.into_iter().map(Self::row_to_federation).collect())
    }

    async fn update_federation(
        &self,
        id: Uuid,
        request: UpdateFederationRequest,
    ) -> Result<Option<Federation>, DatabaseError> {
        let slug = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let row = sqlx::query(
            r#"UPDATE federations SET
                 name = COALESCE($2, name),
                 slug = COALESCE($3, slug),
                 description = COALESCE($4, description)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(&request.name)
        .bind(slug)
        .bind(&request.description)
        .fetch_optional(&*self.pool)
        .await?;
        Ok(row.map(Self::row_to_federation))
    }

    async fn delete_federation(&self, id: Uuid) -> Result<bool, DatabaseError> {
        // clubs.federation_id est ON DELETE SET NULL : le club survit.
        let result = sqlx::query("DELETE FROM federations WHERE id = $1")
            .bind(id)
            .execute(&*self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
