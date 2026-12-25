//! Service d'authentification : inscription, connexion, refresh (rotation),
//! profil courant. JWT HS256 en access token (stateless), refresh token opaque
//! stocké et révocable en base. Mots de passe hashés en Argon2id.

use crate::config::AppConfig;
use crate::db::DatabaseError;
use crate::models::user::{NewUser, UserAccount};
use crate::repositories::user_repository::UserRepository;
use actix_web::{http::StatusCode, HttpResponse};
use argon2::password_hash::phc::{PasswordHash, SaltString};
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::Argon2;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use palet_shared::{
    ApiResponse, AuthResponse, AuthToken, LoginRequest, RefreshTokenRequest, RegisterRequest,
    UserProfile, UserRole, UserStatus,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

pub const ACCESS_TOKEN_TYPE: &str = "access";

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Internal(String),
}

impl actix_web::ResponseError for AuthError {
    fn status_code(&self) -> StatusCode {
        match self {
            AuthError::Validation(_) => StatusCode::BAD_REQUEST,
            AuthError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AuthError::Forbidden(_) => StatusCode::FORBIDDEN,
            AuthError::Conflict(_) => StatusCode::CONFLICT,
            AuthError::NotFound(_) => StatusCode::NOT_FOUND,
            AuthError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(ApiResponse::<()> {
            data: (),
            message: Some(self.to_string()),
            success: false,
        })
    }
}

impl From<DatabaseError> for AuthError {
    fn from(e: DatabaseError) -> Self {
        match e {
            DatabaseError::ValidationError(msg) => AuthError::Conflict(msg),
            DatabaseError::NotFound(msg) => AuthError::NotFound(msg),
            other => AuthError::Internal(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: UserRole,
    pub club_id: Option<String>,
    pub token_type: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate();
    Argon2::default()
        .hash_password_with_salt(password.as_bytes(), salt.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| AuthError::Internal(format!("hash du mot de passe : {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub fn create_token(secret: &str, claims: &Claims) -> Result<String, AuthError> {
    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AuthError::Internal(format!("clé d'encodage JWT : {e}")))?;
    encode(&Header::default(), claims, &key)
        .map_err(|e| AuthError::Internal(format!("création du JWT : {e}")))
}

pub fn validate_token(secret: &str, token: &str, expected_type: &str) -> Result<Claims, AuthError> {
    let key = DecodingKey::from_secret(secret.as_bytes())
        .map_err(|_| AuthError::Unauthorized("Token invalide ou expiré".to_string()))?;
    let data = decode::<Claims>(token, &key, &Validation::default())
        .map_err(|_| AuthError::Unauthorized("Token invalide ou expiré".to_string()))?;
    if data.claims.token_type != expected_type {
        return Err(AuthError::Unauthorized(
            "Type de token inattendu".to_string(),
        ));
    }
    Ok(data.claims)
}

pub struct AuthService {
    users: Arc<dyn UserRepository>,
    jwt_secret: String,
    access_exp_secs: i64,
    refresh_exp_days: i64,
}

impl AuthService {
    pub fn new(users: Arc<dyn UserRepository>, config: &AppConfig) -> Self {
        Self {
            users,
            jwt_secret: config.jwt_secret.clone(),
            access_exp_secs: (config.jwt_expiration_hours as i64) * 3600,
            refresh_exp_days: config.jwt_refresh_expiration_days as i64,
        }
    }

    pub async fn register(&self, request: RegisterRequest) -> Result<AuthResponse, AuthError> {
        let email = request.validated().map_err(AuthError::Validation)?;
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(AuthError::Conflict(format!(
                "Un compte existe déjà pour {email}"
            )));
        }
        let password_hash = hash_password(&request.password)?;
        let user = self
            .users
            .create_user(NewUser {
                email,
                password_hash,
                first_name: request.first_name.trim().to_string(),
                last_name: request.last_name.trim().to_string(),
                // Compte simple à l'inscription : ni rôle supérieur, ni
                // club_id, ni licence (issue #33 — un club_id choisi par le
                // client serait un IDOR sur le périmètre club). Le rattachement
                // club/licence se fait ensuite via l'admin RBAC.
                role: UserRole::Fan,
                club_id: None,
                license_number: None,
                status: UserStatus::Active,
            })
            .await?;
        let token = self.issue_tokens(&user).await?;
        Ok(AuthResponse {
            token,
            user: Self::profile_of(&user),
        })
    }

    pub async fn login(&self, request: LoginRequest) -> Result<AuthResponse, AuthError> {
        let email = request.email.trim().to_lowercase();
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or_else(|| AuthError::Unauthorized("Identifiants invalides".to_string()))?;
        if !verify_password(&request.password, &user.password_hash) {
            return Err(AuthError::Unauthorized(
                "Identifiants invalides".to_string(),
            ));
        }
        self.ensure_active(&user)?;
        self.users.update_last_login(user.id).await?;
        let token = self.issue_tokens(&user).await?;
        Ok(AuthResponse {
            token,
            user: Self::profile_of(&user),
        })
    }

    pub async fn refresh(&self, request: RefreshTokenRequest) -> Result<AuthResponse, AuthError> {
        let stored = self
            .users
            .find_refresh_token(&request.refresh_token)
            .await?
            .ok_or_else(|| AuthError::Unauthorized("Refresh token invalide".to_string()))?;
        if !stored.is_usable(&OffsetDateTime::now_utc()) {
            return Err(AuthError::Unauthorized(
                "Refresh token expiré ou révoqué".to_string(),
            ));
        }
        let user = self
            .users
            .find_by_id(stored.user_id)
            .await?
            .ok_or_else(|| AuthError::Unauthorized("Compte introuvable".to_string()))?;
        self.ensure_active(&user)?;
        self.users
            .revoke_refresh_token(&request.refresh_token)
            .await?;
        let token = self.issue_tokens(&user).await?;
        Ok(AuthResponse {
            token,
            user: Self::profile_of(&user),
        })
    }

    pub async fn me(&self, user_id: Uuid) -> Result<UserProfile, AuthError> {
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AuthError::Unauthorized("Compte introuvable".to_string()))?;
        self.ensure_active(&user)?;
        Ok(Self::profile_of(&user))
    }

    pub async fn logout(&self, refresh_token: &str) -> Result<(), AuthError> {
        self.users.revoke_refresh_token(refresh_token).await?;
        Ok(())
    }

    fn ensure_active(&self, user: &UserAccount) -> Result<(), AuthError> {
        if user.status != UserStatus::Active {
            return Err(AuthError::Unauthorized("Compte désactivé".to_string()));
        }
        Ok(())
    }

    async fn issue_tokens(&self, user: &UserAccount) -> Result<AuthToken, AuthError> {
        let now = OffsetDateTime::now_utc();
        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            role: user.role,
            club_id: user.club_id.map(|c| c.to_string()),
            token_type: ACCESS_TOKEN_TYPE.to_string(),
            iat: now.unix_timestamp(),
            exp: (now + Duration::seconds(self.access_exp_secs)).unix_timestamp(),
        };
        let access_token = create_token(&self.jwt_secret, &claims)?;
        let refresh_token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let expires_at = now + Duration::days(self.refresh_exp_days);
        self.users
            .create_refresh_token(user.id, refresh_token.clone(), expires_at)
            .await?;
        Ok(AuthToken {
            access_token,
            refresh_token,
            expires_in: self.access_exp_secs,
            token_type: "Bearer".to_string(),
        })
    }

    pub fn profile_of(user: &UserAccount) -> UserProfile {
        UserProfile {
            id: user.id,
            email: user.email.clone(),
            username: user.username.clone(),
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
            role: user.role,
            club_id: user.club_id,
            license_number: user.license_number.clone(),
            category: user.category.clone(),
            status: user.status,
            email_verified: user.email_verified,
            created_at: user.created_at,
        }
    }
}

#[cfg(test)]
mod tests;
