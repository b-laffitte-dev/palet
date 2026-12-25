//! Types utilisateur, authentification et DTOs d'administration des comptes.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, SocialLinks, Timestamped};
use crate::serde_helpers::de_option_option;
use crate::validation::{is_valid_email, validate_new_account};

/// Rôle d'un utilisateur, du plus faible au plus élevé.
///
/// Hiérarchie totale : chaque rôle englobe les droits du précédent
/// (`Fan < Joueur < Club < Federation < SuperAdmin`). L'ordre de dérivation
/// de [`Ord`] suit cette hiérarchie (déclaration dans l'ordre croissant).
#[derive(
    Debug,
    Clone,
    Copy,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    /// Compte simple (inscription libre) : accès aux pages réservées aux connectés.
    Fan,
    /// Joueur licencié, rattaché à un club.
    Joueur,
    /// Responsable de club : gestion des effectifs de son club.
    Club,
    /// Fédération (commission départementale/nationale) : arbitrage, administration.
    Federation,
    /// Super admin : accès total, dont la gestion RBAC des utilisateurs.
    SuperAdmin,
}

impl UserRole {
    /// Tous les rôles, du plus faible au plus élevé (listes déroulantes, admin).
    pub const ALL: [UserRole; 5] = [
        UserRole::Fan,
        UserRole::Joueur,
        UserRole::Club,
        UserRole::Federation,
        UserRole::SuperAdmin,
    ];

    /// Niveau hiérarchique : 0 (fan) à 4 (super admin).
    #[must_use]
    pub fn rank(self) -> u8 {
        self as u8
    }

    /// Vrai si ce rôle englobe au moins `other` dans la hiérarchie.
    #[must_use]
    pub fn at_least(self, other: UserRole) -> bool {
        self >= other
    }

    /// Vrai pour le super admin (accès total + gestion RBAC).
    #[must_use]
    pub fn is_super_admin(self) -> bool {
        matches!(self, UserRole::SuperAdmin)
    }

    /// Nom sérialisé snake_case (ex. `super_admin`) — valeur des formulaires.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            UserRole::Fan => "fan",
            UserRole::Joueur => "joueur",
            UserRole::Club => "club",
            UserRole::Federation => "federation",
            UserRole::SuperAdmin => "super_admin",
        }
    }
}

impl std::str::FromStr for UserRole {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "fan" => Ok(UserRole::Fan),
            "joueur" => Ok(UserRole::Joueur),
            "club" => Ok(UserRole::Club),
            "federation" => Ok(UserRole::Federation),
            "super_admin" => Ok(UserRole::SuperAdmin),
            other => Err(format!("rôle inconnu : {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub first_name: String,
    pub last_name: String,

    // Profile
    pub photo: Option<String>,
    pub bio: Option<String>,
    pub phone: Option<String>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub birth_date: Option<OffsetDateTime>,

    // Palet Info
    pub license_number: Option<String>,
    pub club_id: Option<Uuid>,
    pub category: String,
    pub dominant_hand: DominantHand,
    pub play_style: Option<String>,

    // Account
    pub role: UserRole,
    pub permissions: Vec<Permission>,
    pub status: UserStatus,
    pub email_verified: bool,

    // Preferences
    pub preferences: UserPreferences,

    // Security
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub password_last_changed: Option<OffsetDateTime>,
    pub mfa_enabled: bool,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub last_login: Option<OffsetDateTime>,

    // Social
    pub social: SocialLinks,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for User {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for User {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DominantHand {
    Right,
    Left,
    Ambidextrous,
}

impl_str_enum!(DominantHand; Right => "right", Left => "left", Ambidextrous => "ambidextrous");

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    Active,
    Inactive,
    Suspended,
    Banned,
}

impl UserStatus {
    /// Tous les statuts (listes déroulantes d'administration).
    pub const ALL: [UserStatus; 4] = [
        UserStatus::Active,
        UserStatus::Inactive,
        UserStatus::Suspended,
        UserStatus::Banned,
    ];

    /// Nom sérialisé snake_case (ex. `suspended`) — valeur des formulaires.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            UserStatus::Active => "active",
            UserStatus::Inactive => "inactive",
            UserStatus::Suspended => "suspended",
            UserStatus::Banned => "banned",
        }
    }
}

impl std::str::FromStr for UserStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "active" => Ok(UserStatus::Active),
            "inactive" => Ok(UserStatus::Inactive),
            "suspended" => Ok(UserStatus::Suspended),
            "banned" => Ok(UserStatus::Banned),
            other => Err(format!("statut inconnu : {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UserPreferences {
    pub language: String,
    pub timezone: String,
    pub distance_unit: DistanceUnit,
    pub notifications: NotificationsPreferences,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DistanceUnit {
    Metric,
    Imperial,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct NotificationsPreferences {
    pub email: EmailNotifications,
    pub push: PushNotifications,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct EmailNotifications {
    pub results: bool,
    pub news: bool,
    pub reminders: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct PushNotifications {
    pub results: bool,
    pub matches: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub category: PermissionCategory,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PermissionCategory {
    Competition,
    Player,
    Club,
    System,
    Report,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AuthToken {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64, // seconds
    pub token_type: String,
}

/// Inscription d'un nouveau compte (rôle `fan` attribué par défaut).
///
/// Sécurité (issue #33) : `club_id` et `license_number` ne sont **pas**
/// des champs d'inscription — un client ne peut pas choisir son club à la
/// création du compte (sinon IDOR sur le périmètre club). Le rattachement
/// se fait ensuite via l'admin RBAC (`PATCH /admin/users/{id}/role`).
/// Un JSON contenant ces clés est accepté mais les clés sont ignorées.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

impl RegisterRequest {
    /// Normalise l'email (trim + minuscules) et valide la requête.
    ///
    /// Retourne l'email normalisé ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<String, String> {
        validate_new_account(
            &self.email,
            &self.password,
            &self.first_name,
            &self.last_name,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

/// Changement de rôle d'un utilisateur — réservé au super admin (RBAC).
///
/// `club_id` (resp. `license_number`) permet de rattacher le compte à un club
/// (resp. une licence FNSMR) lors du changement de rôle ; omis = inchangé pour
/// la licence, et pour `club_id` : renseigné si le rôle visé est `club`,
/// forcé à `NULL` sinon (un club_id n'a de sens que pour un responsable de
/// club — voir issue #33).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateUserRoleRequest {
    pub role: UserRole,
    #[serde(default)]
    pub club_id: Option<Uuid>,
    #[serde(default)]
    pub license_number: Option<String>,
}

/// Changement de statut d'un compte — réservé au super admin (RBAC).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateUserStatusRequest {
    pub status: UserStatus,
}

/// Profil public d'un utilisateur (jamais de hash de mot de passe).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UserProfile {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub club_id: Option<Uuid>,
    pub license_number: Option<String>,
    pub category: String,
    pub status: UserStatus,
    pub email_verified: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Création d'un compte par le super admin : tous les rôles sont autorisés
/// (contrairement à l'inscription publique qui crée un `fan`).
///
/// `club_id` n'a de sens que pour le rôle `club` (même règle que
/// `UpdateUserRoleRequest`, issue #33) ; `status` vaut `active` par défaut.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AdminCreateUserRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    #[serde(default)]
    pub club_id: Option<Uuid>,
    #[serde(default)]
    pub license_number: Option<String>,
    #[serde(default)]
    pub status: Option<UserStatus>,
}

impl AdminCreateUserRequest {
    /// Normalise l'email (trim + minuscules) et valide la requête.
    ///
    /// Retourne l'email normalisé ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<String, String> {
        validate_new_account(
            &self.email,
            &self.password,
            &self.first_name,
            &self.last_name,
        )
    }
}

/// Mise à jour partielle d'un compte par le super admin (PUT /admin/users/{id}).
///
/// Chaque champ `Some` est appliqué, `None` laisse la valeur en base.
/// `club_id` / `license_number` sont des `Option<Option<…>>` :
/// absent = inchangé, `null` = effacé, valeur = posée.
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AdminUpdateUserRequest {
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub role: Option<UserRole>,
    #[serde(default, deserialize_with = "de_option_option")]
    pub club_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "de_option_option")]
    pub license_number: Option<Option<String>>,
    #[serde(default)]
    pub status: Option<UserStatus>,
}

impl AdminUpdateUserRequest {
    /// Valide les champs fournis ; retourne l'email normalisé s'il est modifié.
    pub fn validated(&self) -> Result<Option<String>, String> {
        let email = match &self.email {
            Some(e) => {
                let normalized = e.trim().to_lowercase();
                if !is_valid_email(&normalized) {
                    return Err(format!("Adresse email invalide : {e}"));
                }
                Some(normalized)
            }
            None => None,
        };
        if let Some(p) = &self.password {
            if p.len() < 8 {
                return Err("Le mot de passe doit contenir au moins 8 caractères".to_string());
            }
        }
        if let Some(n) = &self.first_name {
            if n.trim().is_empty() {
                return Err("Le prénom ne peut pas être vide".to_string());
            }
        }
        if let Some(n) = &self.last_name {
            if n.trim().is_empty() {
                return Err("Le nom ne peut pas être vide".to_string());
            }
        }
        Ok(email)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AuthResponse {
    pub token: AuthToken,
    pub user: UserProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AuthState {
    pub user: Option<User>,
    pub token: Option<AuthToken>,
    pub is_authenticated: bool,
    pub is_loading: bool,
    pub error: Option<String>,
    pub requires_2fa: bool,
    pub two_factor_pending: bool,
}
