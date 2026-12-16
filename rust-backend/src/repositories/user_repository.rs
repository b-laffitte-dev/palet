//! User Repository - opérations de persistance des comptes et refresh tokens

use crate::db::DatabaseError;
use crate::models::user::{NewUser, RefreshToken, UpdateUserAccount, UserAccount};
use crate::repositories::enum_conv::{enum_from_db_string, enum_to_db_string};
use async_trait::async_trait;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create_user(&self, new_user: NewUser) -> Result<UserAccount, DatabaseError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<UserAccount>, DatabaseError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<UserAccount>, DatabaseError>;
    async fn find_by_license(&self, license: &str) -> Result<Option<UserAccount>, DatabaseError>;
    async fn update_last_login(&self, id: Uuid) -> Result<(), DatabaseError>;
    async fn list_users(&self) -> Result<Vec<UserAccount>, DatabaseError>;
    /// Change le rôle d'un compte et applique le rattachement club/licence :
    /// `club_id` est posé tel quel (le handler le force à `None` hors rôle
    /// `club`), `license_number` est posé seulement si `Some` (COALESCE).
    async fn update_user_role(
        &self,
        id: Uuid,
        role: &palet_shared::UserRole,
        club_id: Option<Uuid>,
        license_number: Option<String>,
    ) -> Result<UserAccount, DatabaseError>;
    async fn update_user_status(
        &self,
        id: Uuid,
        status: &palet_shared::UserStatus,
    ) -> Result<UserAccount, DatabaseError>;
    /// Mise à jour partielle d'un compte (super admin) : les champs `None`
    /// de `changes` laissent la valeur en base ; `Some(None)` efface
    /// `club_id` / `license_number`. `NotFound` si le compte n'existe pas.
    async fn update_user(
        &self,
        id: Uuid,
        changes: UpdateUserAccount,
    ) -> Result<UserAccount, DatabaseError>;
    /// Suppression d'un compte (les refresh tokens partent en CASCADE).
    /// Retourne `false` si le compte n'existe pas.
    async fn delete_user(&self, id: Uuid) -> Result<bool, DatabaseError>;
    async fn create_refresh_token(
        &self,
        user_id: Uuid,
        token: String,
        expires_at: OffsetDateTime,
    ) -> Result<RefreshToken, DatabaseError>;
    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, DatabaseError>;
    async fn revoke_refresh_token(&self, token: &str) -> Result<(), DatabaseError>;
    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> Result<(), DatabaseError>;
    async fn delete_expired_tokens(&self, now: OffsetDateTime) -> Result<u64, DatabaseError>;
}

#[derive(Clone)]
pub struct PostgresUserRepository {
    pool: Arc<PgPool>,
}

impl PostgresUserRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    fn row_to_user(row: sqlx::postgres::PgRow) -> Result<UserAccount, DatabaseError> {
        let role_str: String = row.get("role");
        let status_str: String = row.get("status");
        Ok(UserAccount {
            id: row.get("id"),
            email: row.get("email"),
            username: row.get("username"),
            password_hash: row.get("password_hash"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            role: enum_from_db_string(&role_str)?,
            club_id: row.get("club_id"),
            license_number: row.get("license_number"),
            category: row.get("category"),
            status: enum_from_db_string(&status_str)?,
            email_verified: row.get("email_verified"),
            last_login: row.get("last_login"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    fn row_to_token(row: sqlx::postgres::PgRow) -> RefreshToken {
        RefreshToken {
            id: row.get("id"),
            user_id: row.get("user_id"),
            token: row.get("token"),
            expires_at: row.get("expires_at"),
            revoked_at: row.get("revoked_at"),
            created_at: row.get("created_at"),
        }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create_user(&self, new_user: NewUser) -> Result<UserAccount, DatabaseError> {
        let email = new_user.email.clone();
        let now = OffsetDateTime::now_utc();
        let row = sqlx::query(
            r#"
            INSERT INTO users (id, email, password_hash, first_name, last_name, role, club_id, license_number, category, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'senior', 'active', $9, $9)
            RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&new_user.email)
        .bind(&new_user.password_hash)
        .bind(&new_user.first_name)
        .bind(&new_user.last_name)
        .bind(enum_to_db_string(&new_user.role))
        .bind(new_user.club_id)
        .bind(&new_user.license_number)
        .bind(now)
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.constraint() == Some("users_email_key") => {
                DatabaseError::ValidationError(format!("Un compte existe déjà pour {email}"))
            }
            other => DatabaseError::from(other),
        })?;
        Self::row_to_user(row)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<UserAccount>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(&*self.pool)
            .await?;
        row.map(Self::row_to_user).transpose()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<UserAccount>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&*self.pool)
            .await?;
        row.map(Self::row_to_user).transpose()
    }

    async fn find_by_license(&self, license: &str) -> Result<Option<UserAccount>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM users WHERE license_number = $1")
            .bind(license)
            .fetch_optional(&*self.pool)
            .await?;
        row.map(Self::row_to_user).transpose()
    }

    async fn update_last_login(&self, id: Uuid) -> Result<(), DatabaseError> {
        sqlx::query("UPDATE users SET last_login = $1, updated_at = $1 WHERE id = $2")
            .bind(OffsetDateTime::now_utc())
            .bind(id)
            .execute(&*self.pool)
            .await?;
        Ok(())
    }

    async fn list_users(&self) -> Result<Vec<UserAccount>, DatabaseError> {
        let rows = sqlx::query("SELECT * FROM users ORDER BY last_name, first_name")
            .fetch_all(&*self.pool)
            .await?;
        rows.into_iter().map(Self::row_to_user).collect()
    }

    async fn update_user_role(
        &self,
        id: Uuid,
        role: &palet_shared::UserRole,
        club_id: Option<Uuid>,
        license_number: Option<String>,
    ) -> Result<UserAccount, DatabaseError> {
        let row = sqlx::query(
            r#"UPDATE users SET role = $1, club_id = $2, license_number = COALESCE($3, license_number), updated_at = $4
               WHERE id = $5 RETURNING *"#,
        )
        .bind(enum_to_db_string(role))
        .bind(club_id)
        .bind(license_number)
        .bind(OffsetDateTime::now_utc())
        .bind(id)
        .fetch_optional(&*self.pool)
        .await?;
        row.map(Self::row_to_user)
            .transpose()?
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))
    }

    async fn update_user_status(
        &self,
        id: Uuid,
        status: &palet_shared::UserStatus,
    ) -> Result<UserAccount, DatabaseError> {
        let row =
            sqlx::query("UPDATE users SET status = $1, updated_at = $2 WHERE id = $3 RETURNING *")
                .bind(enum_to_db_string(status))
                .bind(OffsetDateTime::now_utc())
                .bind(id)
                .fetch_optional(&*self.pool)
                .await?;
        row.map(Self::row_to_user)
            .transpose()?
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))
    }

    async fn update_user(
        &self,
        id: Uuid,
        changes: UpdateUserAccount,
    ) -> Result<UserAccount, DatabaseError> {
        // club_id / license_number : CASE WHEN pour distinguer "inchangé"
        // (param bool false) de "effacer" (param bool true, valeur NULL).
        let row = sqlx::query(
            r#"UPDATE users SET
                 email = COALESCE($2, email),
                 first_name = COALESCE($3, first_name),
                 last_name = COALESCE($4, last_name),
                 password_hash = COALESCE($5, password_hash),
                 role = COALESCE($6, role),
                 club_id = CASE WHEN $7 THEN $8 ELSE club_id END,
                 license_number = CASE WHEN $9 THEN $10 ELSE license_number END,
                 status = COALESCE($11, status),
                 updated_at = $12
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(&changes.email)
        .bind(&changes.first_name)
        .bind(&changes.last_name)
        .bind(&changes.password_hash)
        .bind(changes.role.as_ref().map(enum_to_db_string))
        .bind(changes.club_id.is_some())
        .bind(changes.club_id.flatten())
        .bind(changes.license_number.is_some())
        .bind(changes.license_number.flatten())
        .bind(changes.status.as_ref().map(enum_to_db_string))
        .bind(OffsetDateTime::now_utc())
        .fetch_optional(&*self.pool)
        .await?;
        row.map(Self::row_to_user)
            .transpose()?
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))
    }

    async fn delete_user(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&*self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn create_refresh_token(
        &self,
        user_id: Uuid,
        token: String,
        expires_at: OffsetDateTime,
    ) -> Result<RefreshToken, DatabaseError> {
        let row = sqlx::query(
            r#"
            INSERT INTO refresh_tokens (id, user_id, token, expires_at, created_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(&token)
        .bind(expires_at)
        .bind(OffsetDateTime::now_utc())
        .fetch_one(&*self.pool)
        .await?;
        Ok(Self::row_to_token(row))
    }

    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, DatabaseError> {
        let row = sqlx::query("SELECT * FROM refresh_tokens WHERE token = $1")
            .bind(token)
            .fetch_optional(&*self.pool)
            .await?;
        Ok(row.map(Self::row_to_token))
    }

    async fn revoke_refresh_token(&self, token: &str) -> Result<(), DatabaseError> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = $1 WHERE token = $2 AND revoked_at IS NULL",
        )
        .bind(OffsetDateTime::now_utc())
        .bind(token)
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = $1 WHERE user_id = $2 AND revoked_at IS NULL",
        )
        .bind(OffsetDateTime::now_utc())
        .bind(user_id)
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn delete_expired_tokens(&self, now: OffsetDateTime) -> Result<u64, DatabaseError> {
        let result = sqlx::query(
            "DELETE FROM refresh_tokens WHERE expires_at < $1 OR revoked_at IS NOT NULL",
        )
        .bind(now)
        .execute(&*self.pool)
        .await?;
        Ok(result.rows_affected())
    }
}
