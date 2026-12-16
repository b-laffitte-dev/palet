//! Modèles de persistance pour les comptes utilisateurs (table `users`) et les
//! refresh tokens (table `refresh_tokens`). Le hash de mot de passe ne sort
//! jamais de ce module : l'API n'expose que `palet_shared::UserProfile`.

use palet_shared::{UserRole, UserStatus};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct UserAccount {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub club_id: Option<Uuid>,
    pub license_number: Option<String>,
    pub category: String,
    pub status: UserStatus,
    pub email_verified: bool,
    pub last_login: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Données de création d'un compte (le hash est déjà calculé par le service).
#[derive(Debug, Clone)]
pub struct NewUser {
    pub email: String,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub club_id: Option<Uuid>,
    pub license_number: Option<String>,
    pub status: UserStatus,
}

/// Mise à jour partielle d'un compte (super admin). `None` = inchangé ;
/// pour `club_id` / `license_number`, `Some(None)` = effacer la valeur.
#[derive(Debug, Clone, Default)]
pub struct UpdateUserAccount {
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub password_hash: Option<String>,
    pub role: Option<UserRole>,
    pub club_id: Option<Option<Uuid>>,
    pub license_number: Option<Option<String>>,
    pub status: Option<UserStatus>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub expires_at: OffsetDateTime,
    pub revoked_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
}

impl RefreshToken {
    pub fn is_usable(&self, now: &OffsetDateTime) -> bool {
        self.revoked_at.is_none() && &self.expires_at > now
    }
}
