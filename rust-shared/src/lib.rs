//! Shared types and utilities for Palet Vendéen

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// (Dé)sérialise un `Option<OffsetDateTime>` en chaîne RFC 3339, comme le
/// faisait `chrono::DateTime<Utc>`.
pub mod serde_option_rfc3339 {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use time::OffsetDateTime;

    #[derive(Serialize, Deserialize)]
    struct Wrapper(#[serde(with = "time::serde::rfc3339")] pub OffsetDateTime);

    pub fn serialize<S: Serializer>(
        value: &Option<OffsetDateTime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.as_ref().map(|v| Wrapper(*v)).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<OffsetDateTime>, D::Error> {
        Ok(Option::<Wrapper>::deserialize(deserializer)?.map(|w| w.0))
    }
}

/// (Dé)sérialise un `Option<Option<T>>` en trois états JSON distincts :
/// champ absent = `None` (inchangé), `null` = `Some(None)` (effacer),
/// valeur = `Some(Some(v))`. Utilisé par les `Update*Request` pour distinguer
/// « non renseigné » de « remis à NULL ».
pub mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S, T>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize,
    {
        match value {
            Some(Some(v)) => v.serialize(serializer),
            _ => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        struct Visitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Visitor<T> {
            type Value = Option<Option<T>>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("null ou une valeur")
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(Some(None))
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Some(None))
            }
            fn visit_some<D2>(self, d: D2) -> Result<Self::Value, D2::Error>
            where
                D2: Deserializer<'de>,
            {
                T::deserialize(d).map(|v| Some(Some(v)))
            }
        }
        deserializer.deserialize_option(Visitor(std::marker::PhantomData))
    }
}

/// Implémente pour un enum métier sérialisé en `snake_case` : la liste
/// `ALL`, `as_str()` et `FromStr` — utilisés par les listes déroulantes de
/// l'espace super admin et les formulaires.
macro_rules! impl_str_enum {
    ($ty:ty; $($variant:ident => $s:literal),+ $(,)?) => {
        impl $ty {
            /// Toutes les variantes (listes déroulantes).
            pub const ALL: &'static [Self] = &[$(<$ty>::$variant),+];

            /// Nom sérialisé snake_case (ex. `in_progress`).
            #[must_use]
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(<$ty>::$variant => $s),+
                }
            }
        }

        impl std::str::FromStr for $ty {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($s => Ok(<$ty>::$variant),)+
                    other => Err(format!("valeur inconnue : {other}")),
                }
            }
        }
    };
}

// ============================================
// COMMON TYPES
// ============================================

/// Trait for identifiable entities
pub trait Identifiable {
    fn id(&self) -> &Uuid;
}

/// Trait for timestamped entities
pub trait Timestamped {
    fn created_at(&self) -> &OffsetDateTime;
    fn updated_at(&self) -> &OffsetDateTime;
}

// ============================================
// USER & AUTHENTICATION TYPES
// ============================================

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

/// Validation stricte d'une adresse email (issue #41) via la crate
/// `validator` : un seul @, partie locale non vide, domaine avec un point,
/// pas d'espaces ni de caractères de contrôle.
#[must_use]
pub fn is_valid_email(email: &str) -> bool {
    use validator::ValidateEmail;
    if !email.validate_email() {
        return false;
    }
    // La spec HTML5 de `validator` accepte les domaines sans point
    // (ex. user@localhost) : on exige un domaine avec au moins un point.
    match email.rsplit_once('@') {
        Some((_, domain)) => {
            domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
        }
        None => false,
    }
}

impl RegisterRequest {
    /// Normalise l'email (trim + minuscules) et valide la requête.
    ///
    /// Retourne l'email normalisé ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<String, String> {
        let email = self.email.trim().to_lowercase();
        // Issue #41 : validation stricte (remplace le split('@') maison).
        if !is_valid_email(&email) {
            return Err(format!("Adresse email invalide : {}", self.email));
        }
        if self.password.len() < 8 {
            return Err("Le mot de passe doit contenir au moins 8 caractères".to_string());
        }
        if self.first_name.trim().is_empty() || self.last_name.trim().is_empty() {
            return Err("Le prénom et le nom sont requis".to_string());
        }
        Ok(email)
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

// ============================================
// SUPER ADMIN — DTOs CRUD (espace /admin)
// ============================================

/// Désérialise un `Option<Option<T>>` en distinguant le champ **absent**
/// (`None`, via `#[serde(default)]`) du **`null` explicite** (`Some(None)`) :
/// pour les DTO d'update partiel, `null` signifie « effacer la valeur ».
pub fn de_option_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    struct OptOptVisitor<T>(std::marker::PhantomData<T>);
    impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for OptOptVisitor<T> {
        type Value = Option<Option<T>>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("null ou une valeur")
        }
        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok(Some(None))
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(Some(None))
        }
        fn visit_some<D2>(self, d: D2) -> Result<Self::Value, D2::Error>
        where
            D2: serde::Deserializer<'de>,
        {
            T::deserialize(d).map(|v| Some(Some(v)))
        }
    }
    deserializer.deserialize_option(OptOptVisitor(std::marker::PhantomData))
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
        let email = self.email.trim().to_lowercase();
        if !is_valid_email(&email) {
            return Err(format!("Adresse email invalide : {}", self.email));
        }
        if self.password.len() < 8 {
            return Err("Le mot de passe doit contenir au moins 8 caractères".to_string());
        }
        if self.first_name.trim().is_empty() || self.last_name.trim().is_empty() {
            return Err("Le prénom et le nom sont requis".to_string());
        }
        Ok(email)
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

/// Création d'une fédération (super admin). Le slug est normalisé via
/// [`slugify`] ; s'il est vide, il est dérivé du nom.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateFederationRequest {
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub description: Option<String>,
}

impl CreateFederationRequest {
    /// Retourne `(name, slug)` normalisés ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<(String, String), String> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("Le nom de la fédération est requis".to_string());
        }
        let source = if self.slug.trim().is_empty() {
            &self.name
        } else {
            &self.slug
        };
        let slug = slugify(source);
        if slug.is_empty() {
            return Err("Le slug de la fédération est invalide".to_string());
        }
        Ok((name, slug))
    }
}

/// Mise à jour partielle d'une fédération (super admin).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateFederationRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

impl UpdateFederationRequest {
    /// Retourne le slug normalisé s'il est fourni, ou un message d'erreur.
    pub fn validated(&self) -> Result<Option<String>, String> {
        match &self.slug {
            Some(s) => {
                let slug = slugify(s);
                if slug.is_empty() {
                    return Err("Le slug de la fédération est invalide".to_string());
                }
                Ok(Some(slug))
            }
            None => Ok(None),
        }
    }
}

/// Mise à jour partielle d'une division (super admin). Le nom, s'il est
/// fourni, est normalisé en majuscules alphanumériques (comme à la création).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateDivisionRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub league: Option<String>,
    #[serde(default)]
    pub season: Option<String>,
}

/// Champs normalisés d'une mise à jour de division : `(name, league, season)`.
pub type ValidatedDivisionUpdate = (Option<String>, Option<String>, Option<String>);

impl UpdateDivisionRequest {
    /// Retourne `(name, league, season)` normalisés (les `Some` uniquement).
    pub fn validated(&self) -> Result<ValidatedDivisionUpdate, String> {
        let name = match &self.name {
            Some(n) => {
                let upper = n.trim().to_uppercase();
                if upper.is_empty()
                    || upper.len() > 12
                    || !upper.chars().all(|c| c.is_ascii_alphanumeric())
                {
                    return Err(
                        "Le nom de la division doit être alphanumérique (12 caractères max)"
                            .to_string(),
                    );
                }
                Some(upper)
            }
            None => None,
        };
        let league = self.league.as_ref().map(|l| l.trim().to_string());
        if let Some(l) = &league {
            if l.is_empty() {
                return Err("La ligue (département) ne peut pas être vide".to_string());
            }
        }
        let season = self.season.as_ref().map(|s| s.trim().to_string());
        if let Some(s) = &season {
            if s.is_empty() {
                return Err("La saison ne peut pas être vide".to_string());
            }
        }
        Ok((name, league, season))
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

#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct SocialLinks {
    pub facebook: Option<String>,
    pub twitter: Option<String>,
    pub instagram: Option<String>,
}

// ============================================
// CLUB TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Club {
    pub id: Uuid,
    pub name: String,
    pub nickname: Option<String>,
    pub code: String,
    pub logo: Option<String>,

    // Location
    pub address: Option<String>,
    pub city: String,
    pub postal_code: Option<String>,

    // Affiliation
    pub league: String,
    /// Divisions auxquelles le club est affecté (table jonction
    /// `club_divisions`). Un club peut jouer dans plusieurs divisions, avec
    /// une équipe par division.
    #[serde(default)]
    pub divisions: Vec<Division>,
    /// Fédération de rattachement (colonne `federation_id`, NULL possible).
    #[serde(default)]
    pub federation_id: Option<Uuid>,
    pub status: ClubStatus,

    // Stats
    pub players_count: i32,
    pub teams_count: i32,

    // Contact
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub website: Option<String>,

    // Social
    pub social: SocialLinks,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Club {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Club {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClubStatus {
    Active,
    Inactive,
    Suspended,
}

impl_str_enum!(ClubStatus; Active => "active", Inactive => "inactive", Suspended => "suspended");

// ============================================
// FEDERATION TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Federation {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl Identifiable for Federation {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

// ============================================
// DIVISION TYPES
// ============================================

/// A departmental division (D1, D2, D3…) of a league (département).
///
/// Divisions are dynamic: the federal space (`/federation`) can create as
/// many as needed for a league and season, and the home page renders one tab
/// per division.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Division {
    pub id: Uuid,
    /// Short label shown on the tab, e.g. "D1"
    pub name: String,
    /// Department league, e.g. "Deux-Sèvres"
    pub league: String,
    /// Season, e.g. "2026-2027"
    pub season: String,
    /// Display order of the tab (1 = first)
    pub position: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Division {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Division {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateDivisionRequest {
    pub name: String,
    pub league: String,
    pub season: String,
}

impl CreateDivisionRequest {
    /// Normalize (trim, uppercase name) and validate the request.
    ///
    /// Returns the normalized `(name, league, season)` or an error message
    /// suitable for a 400 response.
    pub fn validated(&self) -> Result<(String, String, String), String> {
        let name = self.name.trim().to_uppercase();
        if name.is_empty() {
            return Err("Le nom de la division est requis (ex. D4)".to_string());
        }
        if name.len() > 12 || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(
                "Le nom de la division doit être alphanumérique (12 caractères max)".to_string(),
            );
        }
        let league = self.league.trim().to_string();
        if league.is_empty() {
            return Err("La ligue (département) est requise".to_string());
        }
        let season = self.season.trim().to_string();
        if season.is_empty() {
            return Err("La saison est requise (ex. 2026-2027)".to_string());
        }
        Ok((name, league, season))
    }
}

// ============================================
// PLAYER TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Player {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub full_name: String,
    pub alias: Option<String>,
    pub email: String,
    pub photo: Option<String>,
    pub status: PlayerStatus,

    // Personal info
    #[serde(with = "time::serde::rfc3339")]
    pub birth_date: OffsetDateTime,
    pub age: i32,
    pub birth_place: Option<String>,
    pub nationality: String,
    pub dominant_hand: DominantHand,
    pub play_style: Option<String>,

    // Contact info
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,

    // Club info
    pub club_id: Uuid,
    pub club_number: Option<String>,
    pub category: String,

    // License info
    pub license_number: String,
    #[serde(with = "time::serde::rfc3339")]
    pub license_date: OffsetDateTime,
    pub license_status: LicenseStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub registration_date: OffsetDateTime,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Player {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Player {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlayerStatus {
    Active,
    Inactive,
    Suspended,
    Banned,
}

impl_str_enum!(PlayerStatus; Active => "active", Inactive => "inactive", Suspended => "suspended", Banned => "banned");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LicenseStatus {
    Valid,
    Expired,
    Pending,
}

impl_str_enum!(LicenseStatus; Valid => "valid", Expired => "expired", Pending => "pending");

// ============================================
// TEAM TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Team {
    pub id: Uuid,
    pub name: String,
    pub club_id: Uuid,
    /// Division dans laquelle cette équipe joue (une équipe par division et
    /// par club). NULL si l'équipe n'est affectée à aucune division.
    #[serde(default)]
    pub division_id: Option<Uuid>,
    pub captain_id: Option<Uuid>,
    pub logo: Option<String>,

    // Stats
    pub stats: TeamStats,

    // Status
    pub status: TeamStatus,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Team {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Team {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, Default, PartialEq)]
pub struct TeamStats {
    pub matches: i32,
    pub wins: i32,
    pub draws: i32,
    pub losses: i32,
    pub points_for: i32,
    pub points_against: i32,
    pub diff: i32,
    pub points: i32,
    pub win_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TeamStatus {
    Active,
    Inactive,
    Disbanded,
}

impl_str_enum!(TeamStatus; Active => "active", Inactive => "inactive", Disbanded => "disbanded");

// ============================================
// COMPETITION TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionType {
    Championship,
    Tournament,
    Cup,
    Friendly,
}

impl_str_enum!(CompetitionType; Championship => "championship", Tournament => "tournament", Cup => "cup", Friendly => "friendly");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionCategory {
    Individual,
    Doublette,
    Triplette,
}

impl_str_enum!(CompetitionCategory; Individual => "individual", Doublette => "doublette", Triplette => "triplette");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionMaterial {
    Fonte,
    Laiton,
    Bois,
    Mixte,
}

impl_str_enum!(CompetitionMaterial; Fonte => "fonte", Laiton => "laiton", Bois => "bois", Mixte => "mixte");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionStatus {
    Pending,
    Registration,
    InProgress,
    Completed,
    Cancelled,
}

impl_str_enum!(CompetitionStatus; Pending => "pending", Registration => "registration", InProgress => "in_progress", Completed => "completed", Cancelled => "cancelled");

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Competition {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub competition_type: CompetitionType,
    pub category: CompetitionCategory,
    pub material: CompetitionMaterial,
    pub season: String,

    // Details
    pub description: Option<String>,
    pub location: Option<String>,

    // Structure
    pub divisions: Vec<String>,
    pub format: CompetitionFormat,

    // Dates
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,

    // Status
    pub status: CompetitionStatus,
    pub current_journee: Option<i32>,
    pub total_journees: Option<i32>,
    pub current_phase: Option<String>,

    // Participants
    pub max_teams: Option<i32>,
    pub registered_teams: i32,

    // Scoring
    pub points_type: PointsType,
    pub win_points: i32,
    pub draw_points: i32,
    pub loss_points: i32,

    // Settings
    pub auto_registration: bool,
    pub manual_validation: bool,
    pub is_public: bool,
    pub is_archived: bool,

    // Organizer
    pub organizer_id: Uuid,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Competition {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Competition {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionFormat {
    RoundRobin,
    League,
    Groups,
    Knockout,
}

impl_str_enum!(CompetitionFormat; RoundRobin => "round_robin", League => "league", Groups => "groups", Knockout => "knockout");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PointsType {
    P13,
    P15,
}

impl_str_enum!(PointsType; P13 => "p13", P15 => "p15");

// ============================================
// CHAMPIONSHIP TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Championship {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub season: String,
    pub description: Option<String>,
    pub league: String,
    pub divisions: Vec<String>,
    pub total_journees: i32,
    pub journee_duration: Option<String>,
    pub classification_rules: ClassificationRules,
    pub status: CompetitionStatus,
    pub current_journee: Option<i32>,
    pub current_phase: Option<String>,
    pub organizer_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ClassificationRules {
    pub primary: ClassificationPrimary,
    pub secondary: ClassificationSecondary,
    pub tertiary: ClassificationTertiary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationPrimary {
    Points,
    WinRate,
    Diff,
}

impl_str_enum!(ClassificationPrimary; Points => "points", WinRate => "win_rate", Diff => "diff");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationSecondary {
    Diff,
    PointsFor,
    HeadToHead,
}

impl_str_enum!(ClassificationSecondary; Diff => "diff", PointsFor => "points_for", HeadToHead => "head_to_head");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationTertiary {
    PointsFor,
    PointsAgainst,
}

impl_str_enum!(ClassificationTertiary; PointsFor => "points_for", PointsAgainst => "points_against");

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ChampionshipClassification {
    pub division: String,
    pub journee: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub teams: Vec<ChampionshipTeam>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ChampionshipTeam {
    pub position: i32,
    pub team_id: Uuid,
    pub stats: TeamStats,
    pub form: Vec<MatchResult>,
    pub status: TeamClassificationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchResult {
    Win,
    Draw,
    Loss,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TeamClassificationStatus {
    Qualified,
    Barrage,
    Relegated,
    Safe,
}

// ============================================
// TOURNAMENT TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Tournament {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub competition_type: CompetitionType,
    pub category: CompetitionCategory,
    pub material: CompetitionMaterial,
    pub season: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub divisions: Vec<String>,
    pub format: CompetitionFormat,

    // Dates
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,

    // Status
    pub status: CompetitionStatus,
    pub current_phase: Option<String>,

    // Registration
    pub fee: Option<f64>,
    pub payment_required: bool,
    pub payment_methods: Vec<String>,

    // Rules
    pub rules: Option<String>,
    pub eligibility: TournamentEligibility,

    // Participants
    pub max_teams: Option<i32>,
    pub registered_teams: i32,

    // Scoring
    pub points_type: PointsType,
    pub win_points: i32,
    pub draw_points: i32,
    pub loss_points: i32,

    // Settings
    pub auto_registration: bool,
    pub manual_validation: bool,
    pub is_public: bool,
    pub is_archived: bool,

    // Organizer
    pub organizer_id: Uuid,

    // Phases
    pub phases: Vec<TournamentPhase>,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TournamentPhase {
    pub id: Uuid,
    pub name: String,
    pub phase_type: TournamentPhaseType,
    pub order: i32,
    pub matches: Vec<TournamentMatch>,
    pub groups: Option<Vec<TournamentGroup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TournamentPhaseType {
    Group,
    Knockout,
    Final,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TournamentGroup {
    pub id: Uuid,
    pub name: String,
    pub team_ids: Vec<Uuid>,
    pub matches: Vec<TournamentMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TournamentMatch {
    pub id: Uuid,
    pub team1_id: Option<Uuid>,
    pub team2_id: Option<Uuid>,
    pub team1_score: Option<i32>,
    pub team2_score: Option<i32>,
    pub winner_id: Option<Uuid>,
    pub status: MatchStatus,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub date: Option<OffsetDateTime>,
    pub time: Option<String>,
    pub location: Option<String>,
    pub round: String,
    pub manche: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TournamentEligibility {
    pub require_license: bool,
    pub require_club: bool,
    pub categories: Vec<CompetitionCategory>,
    pub divisions: Vec<String>,
    pub max_players_per_club: Option<i32>,
    pub min_players: i32,
    pub max_players: i32,
}

// ============================================
// MATCH TYPES
// ============================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchStatus {
    Scheduled,
    InProgress,
    Completed,
    Postponed,
    Cancelled,
    Disputed,
}

impl MatchStatus {
    /// Toutes les valeurs sérialisées (snake_case), ex. pour un message d'erreur.
    pub const ALL_STR: [&'static str; 6] = [
        "scheduled",
        "in_progress",
        "completed",
        "postponed",
        "cancelled",
        "disputed",
    ];

    /// Nom sérialisé snake_case (ex. `in_progress`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            MatchStatus::Scheduled => "scheduled",
            MatchStatus::InProgress => "in_progress",
            MatchStatus::Completed => "completed",
            MatchStatus::Postponed => "postponed",
            MatchStatus::Cancelled => "cancelled",
            MatchStatus::Disputed => "disputed",
        }
    }
}

impl std::str::FromStr for MatchStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "scheduled" => Ok(MatchStatus::Scheduled),
            "in_progress" => Ok(MatchStatus::InProgress),
            "completed" => Ok(MatchStatus::Completed),
            "postponed" => Ok(MatchStatus::Postponed),
            "cancelled" => Ok(MatchStatus::Cancelled),
            "disputed" => Ok(MatchStatus::Disputed),
            other => Err(format!(
                "statut inconnu : {other} (valeurs possibles : {})",
                MatchStatus::ALL_STR.join(", ")
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Match {
    pub id: Uuid,
    pub competition_id: Uuid,
    pub competition_type: CompetitionType,
    pub journee: Option<i32>,
    pub phase: Option<String>,
    pub round: Option<String>,

    // Teams
    pub team1_id: Uuid,
    pub team2_id: Uuid,

    // Scores
    pub team1_score: Option<i32>,
    pub team2_score: Option<i32>,
    pub winner: Option<MatchWinner>,

    // Manche scores
    pub manches: Option<Vec<MancheScore>>,
    pub best_of: Option<i32>,
    pub current_manche: Option<i32>,
    pub current_scores: Option<CurrentScores>,

    // Status
    pub status: MatchStatus,
    pub verified: bool,
    pub verified_by: Option<Uuid>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub verified_at: Option<OffsetDateTime>,

    // Details
    #[serde(with = "time::serde::rfc3339")]
    pub date: OffsetDateTime,
    pub time: Option<String>,
    pub location: Option<String>,
    pub duration: Option<String>,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub ended_at: Option<OffsetDateTime>,
}

impl Identifiable for Match {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Match {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchWinner {
    Team1,
    Team2,
    Draw,
}

impl_str_enum!(MatchWinner; Team1 => "team1", Team2 => "team2", Draw => "draw");

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct MancheScore {
    pub number: i32,
    pub team1: i32,
    pub team2: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<MatchWinner>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CurrentScores {
    pub team1: i32,
    pub team2: i32,
    pub manche: i32,
}

// ============================================
// FEUILLE DE MATCH (Match Sheet)
// ============================================

/// Joueur inscrit sur la feuille de match (jusqu'à 6 par équipe, P-1 à P-6).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct MatchSheetPlayer {
    /// Numéro de poste sur la feuille (1 à 6, correspond à P-1 … P-6).
    pub position: i32,
    /// Joueur licencié référencé (si sélectionné dans l'effectif).
    pub player_id: Option<Uuid>,
    /// Nom / Prénom saisi sur la feuille.
    pub nom_prenom: String,
    /// Numéro de licence.
    pub licence: Option<String>,
    /// Indicateur « Jeune » (case à cocher sur la feuille papier).
    pub jeune: bool,
    /// Points marqués par ce joueur.
    pub points_marques: Option<i32>,
    /// Points encaissés par ce joueur.
    pub points_encaisses: Option<i32>,
}

/// Feuille de match officielle (Commission Deux-Sévrienne du Palet).
///
/// Reprend le formulaire papier « Feuille de Match 2026-2027 » : clubs A/B,
/// championnat, division, date, journée, horaires, composition des équipes
/// (P-1 à P-6), scores, signatures des responsables et remarques.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct MatchSheet {
    pub id: Uuid,
    pub match_id: Uuid,

    // En-tête
    pub championnat: Option<String>,
    pub division: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub date: OffsetDateTime,
    pub journee: Option<i32>,
    pub heure_debut: Option<String>,
    pub heure_fin: Option<String>,
    pub temps_match: Option<String>,
    pub lieu: Option<String>,

    // Clubs
    pub club_a_id: Uuid,
    pub club_b_id: Uuid,
    pub nom_responsable_a: Option<String>,
    pub nom_responsable_b: Option<String>,

    // Composition (P-1 à P-6 par équipe)
    pub joueurs_a: Vec<MatchSheetPlayer>,
    pub joueurs_b: Vec<MatchSheetPlayer>,

    // Scores
    pub score_a: Option<i32>,
    pub score_b: Option<i32>,
    pub plaque: Option<String>,
    pub exempts_a: Option<i32>,
    pub exempts_b: Option<i32>,

    // Pied de feuille
    pub remarques: Option<String>,
    pub signature_a: Option<String>,
    pub signature_b: Option<String>,

    // Timestamps
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for MatchSheet {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for MatchSheet {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
}

/// Requête de création / mise à jour d'une feuille de match.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpsertMatchSheetRequest {
    pub championnat: Option<String>,
    pub division: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub date: OffsetDateTime,
    pub journee: Option<i32>,
    pub heure_debut: Option<String>,
    pub heure_fin: Option<String>,
    pub temps_match: Option<String>,
    pub lieu: Option<String>,
    pub club_a_id: Uuid,
    pub club_b_id: Uuid,
    pub nom_responsable_a: Option<String>,
    pub nom_responsable_b: Option<String>,
    #[serde(default)]
    pub joueurs_a: Vec<MatchSheetPlayer>,
    #[serde(default)]
    pub joueurs_b: Vec<MatchSheetPlayer>,
    pub score_a: Option<i32>,
    pub score_b: Option<i32>,
    pub plaque: Option<String>,
    pub exempts_a: Option<i32>,
    pub exempts_b: Option<i32>,
    pub remarques: Option<String>,
    pub signature_a: Option<String>,
    pub signature_b: Option<String>,
}

// ============================================
// TEAM MEMBERSHIP (effectifs des équipes)
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TeamMemberRole {
    Captain,
    Member,
}

impl_str_enum!(TeamMemberRole; Captain => "captain", Member => "member");

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TeamMember {
    pub team_id: Uuid,
    pub player_id: Uuid,
    pub role: TeamMemberRole,
    pub position: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
}

/// Membre d'équipe avec sa fiche joueur jointe (GET /equipes/{id}/effectif).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct TeamMemberWithPlayer {
    pub team_id: Uuid,
    pub player_id: Uuid,
    pub role: TeamMemberRole,
    pub position: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
    pub player: Player,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateTeamRequest {
    pub name: String,
    pub club_id: Uuid,
    /// Division de rattachement (doit faire partie des divisions du club).
    #[serde(default)]
    pub division_id: Option<Uuid>,
    pub captain_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateTeamRequest {
    pub name: Option<String>,
    /// `Some(Some(id))` = affecter à cette division, `Some(None)` = retirer
    /// de la division, `None` = inchangé.
    #[serde(default, with = "crate::double_option")]
    pub division_id: Option<Option<Uuid>>,
    pub captain_id: Option<Uuid>,
    pub status: Option<TeamStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AddTeamMemberRequest {
    pub player_id: Uuid,
    pub role: Option<TeamMemberRole>,
    pub position: Option<String>,
}

// ============================================
// COMPETITIONS (tournois, coupes, opens) + INSCRIPTIONS
// ============================================

/// Une compétition "événement" (tournoi/coupe/open), distincte du championnat
/// de ligue (table `championships`). Ses matchs vivent dans `matches` avec
/// `competition_type` = tournoi/coupe/amical.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CompetitionEvent {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub competition_type: CompetitionType,
    pub category: CompetitionCategory,
    pub material: CompetitionMaterial,
    pub season: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub format: CompetitionFormat,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,
    pub status: CompetitionStatus,
    pub max_teams: Option<i32>,
    /// Nombre d'inscriptions (tous statuts), calculé à la lecture.
    pub registered_teams: i32,
    pub fee: Option<f64>,
    pub is_public: bool,
    pub organizer_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateCompetitionRequest {
    pub name: String,
    pub code: Option<String>,
    pub competition_type: CompetitionType,
    pub category: CompetitionCategory,
    pub material: CompetitionMaterial,
    pub season: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub format: CompetitionFormat,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,
    pub max_teams: Option<i32>,
    pub fee: Option<f64>,
    pub is_public: bool,
    pub organizer_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct UpdateCompetitionRequest {
    pub name: Option<String>,
    pub code: Option<String>,
    pub status: Option<CompetitionStatus>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub format: Option<CompetitionFormat>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,
    pub max_teams: Option<i32>,
    pub fee: Option<f64>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct RegisterTeamRequest {
    pub team_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RegistrationStatus {
    Pending,
    Confirmed,
    Waitlist,
    Cancelled,
}

impl_str_enum!(RegistrationStatus; Pending => "pending", Confirmed => "confirmed", Waitlist => "waitlist", Cancelled => "cancelled");

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Registration {
    pub competition_id: Uuid,
    pub team_id: Uuid,
    pub status: RegistrationStatus,
    pub registered_by: Uuid,
    pub paid: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub confirmed_at: Option<OffsetDateTime>,
    pub confirmed_by: Option<Uuid>,
}

// ============================================
// ACTUALITÉS (news)
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct NewsArticle {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub image: Option<String>,
    pub category: String,
    pub author_id: Option<Uuid>,
    /// Nom affiché de l'auteur (jointure users), rempli par le backend.
    #[serde(default)]
    pub author_name: Option<String>,
    pub published: bool,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub published_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateNewsRequest {
    pub title: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub image: Option<String>,
    #[serde(default = "default_news_category")]
    pub category: String,
    #[serde(default)]
    pub published: bool,
}

fn default_news_category() -> String {
    "general".to_string()
}

impl CreateNewsRequest {
    /// Normalise (trim) et valide la requête (issue #50) : titre et contenu
    /// requis (non vides après trim), titre limité à 200 caractères.
    ///
    /// Retourne la requête normalisée ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<CreateNewsRequest, String> {
        let mut req = self.clone();
        req.title = req.title.trim().to_string();
        if req.title.is_empty() {
            return Err("Le titre est requis".to_string());
        }
        if req.title.chars().count() > 200 {
            return Err("Le titre dépasse 200 caractères".to_string());
        }
        req.content = req.content.trim().to_string();
        if req.content.is_empty() {
            return Err("Le contenu est requis".to_string());
        }
        Ok(req)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct UpdateNewsRequest {
    pub title: Option<String>,
    pub excerpt: Option<String>,
    pub content: Option<String>,
    pub image: Option<String>,
    pub category: Option<String>,
    pub published: Option<bool>,
}

/// Slug URL depuis un titre : minuscules, accents retirés, non-alphanum → tiret.
pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = true;
    for ch in input.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let mapped = match lower {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'ì' | 'î' | 'ï' => 'i',
            'ò' | 'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        };
        if mapped.is_ascii_alphanumeric() {
            out.push(mapped);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

// ============================================
// API RESPONSE TYPES
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: Option<String>,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ApiError {
    pub message: String,
    pub code: String,
    pub status_code: u16,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Pagination {
    pub current: i64,
    pub total: i64,
    pub page_size: i64,
    pub total_items: i64,
    pub has_next: bool,
    pub has_previous: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: Pagination,
}

/// Paramètres de pagination `?page=&limit=` (issue #42).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

/// Défauts et bornes : page >= 1 (défaut 1), 1 <= limit <= 100 (défaut 20).
pub const DEFAULT_PAGE: i64 = 1;
pub const DEFAULT_LIMIT: i64 = 20;
pub const MAX_LIMIT: i64 = 100;

impl PaginationParams {
    /// Retourne `(page, limit)` validés ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<(i64, i64), String> {
        let page = self.page.unwrap_or(DEFAULT_PAGE);
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        if page < 1 {
            return Err(format!("Paramètre page invalide : {page} (attendu >= 1)"));
        }
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!(
                "Paramètre limit invalide : {limit} (attendu entre 1 et {MAX_LIMIT})"
            ));
        }
        Ok((page, limit))
    }
}

impl Pagination {
    /// Construit une `Pagination` réelle à partir du nombre total d'items.
    #[must_use]
    pub fn compute(total_items: i64, page: i64, page_size: i64) -> Self {
        let total = if total_items <= 0 {
            0
        } else {
            (total_items + page_size - 1) / page_size
        };
        Pagination {
            current: page,
            total,
            page_size,
            total_items,
            has_next: page < total,
            has_previous: page > 1,
        }
    }
}

/// Découpe une liste en page et construit la `Pagination` réelle (issue #42).
#[must_use]
pub fn paginate_slice<T: Clone>(items: &[T], page: i64, limit: i64) -> (Vec<T>, Pagination) {
    let total_items = items.len() as i64;
    let start = (page - 1) * limit;
    let data = if start >= total_items {
        Vec::new()
    } else {
        let end = (start + limit).min(total_items) as usize;
        items[start as usize..end].to_vec()
    };
    let pagination = Pagination::compute(total_items, page, limit);
    (data, pagination)
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct HealthCheck {
    pub statut: String,
    pub version: String,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub database: DatabaseStatus,
    pub cache: CacheStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseStatus {
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CacheStatus {
    Connected,
    Disconnected,
}

// ============================================
// REQUEST/RESPONSE DTOs - MATCH
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateMatchRequest {
    pub competition_id: Uuid,
    pub competition_type: CompetitionType,
    pub team1_id: Uuid,
    pub team2_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub date: OffsetDateTime,
    pub location: Option<String>,
    pub journee: Option<i32>,
    pub phase: Option<String>,
    pub round: Option<String>,
    pub best_of: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateMatchRequest {
    pub team1_score: Option<i32>,
    pub team2_score: Option<i32>,
    pub status: Option<MatchStatus>,
    pub winner: Option<MatchWinner>,
    pub verified: Option<bool>,
}

// ============================================
// REQUEST/RESPONSE DTOs - CHAMPIONSHIP
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateChampionshipRequest {
    pub name: String,
    pub code: Option<String>,
    pub season: String,
    pub description: Option<String>,
    pub league: String,
    pub divisions: Vec<String>,
    pub total_journees: i32,
    pub journee_duration: Option<String>,
    pub classification_rules: ClassificationRules,
    pub organizer_id: Uuid,
}

impl CreateChampionshipRequest {
    /// Normalise (trim) et valide la requête (issue #49) : nom, saison et
    /// ligue requis, `divisions` non vide, `total_journees > 0`.
    ///
    /// Retourne la requête normalisée ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<CreateChampionshipRequest, String> {
        let mut req = self.clone();
        req.name = req.name.trim().to_string();
        if req.name.is_empty() {
            return Err("Le nom du championnat est requis".to_string());
        }
        req.season = req.season.trim().to_string();
        if req.season.is_empty() {
            return Err("La saison est requise (ex. 2026-2027)".to_string());
        }
        req.league = req.league.trim().to_string();
        if req.league.is_empty() {
            return Err("La ligue (département) est requise".to_string());
        }
        if req.divisions.is_empty() {
            return Err("Au moins une division est requise (ex. [\"D1\"])".to_string());
        }
        if req.total_journees <= 0 {
            return Err(format!(
                "total_journees doit être strictement positif (reçu {})",
                req.total_journees
            ));
        }
        Ok(req)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateChampionshipRequest {
    pub name: Option<String>,
    pub code: Option<String>,
    pub season: Option<String>,
    pub description: Option<String>,
    pub league: Option<String>,
    pub divisions: Option<Vec<String>>,
    pub total_journees: Option<i32>,
    pub journee_duration: Option<String>,
    pub classification_rules: Option<ClassificationRules>,
    pub status: Option<CompetitionStatus>,
    pub current_journee: Option<i32>,
    pub current_phase: Option<String>,
}

// ============================================
// REQUEST/RESPONSE DTOs - CLUB
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateClubRequest {
    pub name: String,
    pub nickname: Option<String>,
    pub code: String,
    pub city: String,
    pub postal_code: Option<String>,
    pub league: String,
    /// Divisions initiales du club (IDs de la table `divisions`).
    #[serde(default)]
    pub division_ids: Vec<Uuid>,
    pub federation_id: Uuid,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub website: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateClubRequest {
    pub name: Option<String>,
    pub nickname: Option<String>,
    pub code: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub league: Option<String>,
    /// Remplace l'ensemble des divisions du club (table jonction
    /// `club_divisions`). `None` = inchangé, `Some(vec![])` = retirer toutes
    /// les divisions.
    #[serde(default)]
    pub division_ids: Option<Vec<Uuid>>,
    /// `Some(Some(id))` = rattacher à cette fédération, `Some(None)` =
    /// détacher (NULL), `None` = laisser inchangé.
    #[serde(default, with = "crate::double_option")]
    pub federation_id: Option<Option<Uuid>>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub website: Option<String>,
}

/// Affectation d'une division à un club — POST /clubs/{id}/divisions.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AssignDivisionToClubRequest {
    pub division_id: Uuid,
}

/// Une affectation club ↔ division avec les infos de la division jointes —
/// réponse de GET /clubs/{id}/divisions.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ClubDivision {
    pub club_id: Uuid,
    pub division: Division,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreatePlayerRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    #[serde(with = "time::serde::rfc3339")]
    pub birth_date: OffsetDateTime,
    pub nationality: String,
    pub dominant_hand: DominantHand,
    pub category: String,
    pub club_id: Uuid,
    pub license_number: Option<String>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub license_date: Option<OffsetDateTime>,
}

impl CreatePlayerRequest {
    /// Normalise l'email (trim + minuscules) et valide son format (issue #46,
    /// même règle que `POST /admin/users` via `is_valid_email`).
    ///
    /// Retourne l'email normalisé ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<String, String> {
        let email = self.email.trim().to_lowercase();
        if !is_valid_email(&email) {
            return Err(format!("Adresse email invalide : {}", self.email));
        }
        Ok(email)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateTournamentRequest {
    pub name: String,
    pub code: Option<String>,
    pub competition_type: CompetitionType,
    pub category: CompetitionCategory,
    pub material: CompetitionMaterial,
    pub season: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub divisions: Vec<String>,
    pub format: CompetitionFormat,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_start: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub registration_end: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub start_date: Option<OffsetDateTime>,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub end_date: Option<OffsetDateTime>,
    pub fee: Option<f64>,
    pub payment_required: bool,
    pub payment_methods: Vec<String>,
    pub rules: Option<String>,
    pub max_teams: Option<i32>,
    pub auto_registration: bool,
    pub manual_validation: bool,
    pub is_public: bool,
    pub organizer_id: Uuid,
}

// ============================================
// UTILITY FUNCTIONS
// ============================================

/// Generate a new UUID v4
pub fn generate_uuid() -> Uuid {
    Uuid::new_v4()
}

/// Get current UTC timestamp
pub fn now_utc() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// Format date for display
pub fn format_date(date: &OffsetDateTime) -> String {
    date.format(&time::macros::format_description!("[year]-[month]-[day]"))
        .unwrap_or_default()
}

/// Format date and time for display
pub fn format_datetime(date: &OffsetDateTime) -> String {
    date.format(&time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second]"
    ))
    .unwrap_or_default()
}

// ============================================
// VAGUE 3 : RECHERCHE, DISPONIBILITÉS, NOTIFICATIONS, STATS
// ============================================

/// Résultat global de la recherche — GET /recherche?q=
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct SearchResults {
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
    pub teams: Vec<Team>,
    pub competitions: Vec<CompetitionEvent>,
    pub news: Vec<NewsArticle>,
}

/// Statut de disponibilité d'un joueur pour un match (Module 8, E3).
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AvailabilityStatus {
    Disponible,
    Indisponible,
    Incertain,
}

impl_str_enum!(AvailabilityStatus; Disponible => "disponible", Indisponible => "indisponible", Incertain => "incertain");

/// Déclaration de disponibilité — ligne de `match_disponibilites`.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct MatchAvailability {
    pub match_id: Uuid,
    pub player_id: Uuid,
    pub status: AvailabilityStatus,
    pub commentaire: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Corps de POST /matchs/{id}/dispo
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct SetAvailabilityRequest {
    pub player_id: Uuid,
    pub status: AvailabilityStatus,
    pub commentaire: Option<String>,
}

/// Récap des dispo d'un match — GET /matchs/{id}/dispos
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct AvailabilitySummary {
    pub total: i64,
    pub disponibles: i64,
    pub indisponibles: i64,
    pub incertains: i64,
    pub disponibilites: Vec<MatchAvailability>,
}

/// Notification in-app — table `notifications`.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AppNotification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub link: Option<String>,
    pub read: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Compteur de notifications non lues — GET /notifications/count
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UnreadCount {
    pub unread: i64,
}

/// Statistiques d'un joueur — GET /stats/joueur/{id}
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct PlayerStats {
    pub player_id: Uuid,
    pub matches_played: i64,
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
    pub points_for: i64,
    pub points_against: i64,
    pub avg_points_for: f64,
    pub win_rate: f64,
    /// Dispo déclarées (disponible = présent ou incertain) / total déclarées.
    pub disponibilites_declarees: i64,
    pub taux_disponible: f64,
}

/// Statistiques d'un club — GET /stats/club/{id}
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct ClubStats {
    pub club_id: Uuid,
    pub teams_count: i64,
    pub players_count: i64,
    pub matches_played: i64,
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
    pub points_for: i64,
    pub points_against: i64,
    pub win_rate: f64,
}

/// Statistiques d'une compétition — GET /stats/competition/{id}
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct CompetitionStats {
    pub competition_id: Uuid,
    pub total_matches: i64,
    pub completed: i64,
    pub in_progress: i64,
    pub scheduled: i64,
    pub verified: i64,
    pub avg_total_points: f64,
    pub best_total_points: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #42 : paramètres de pagination validés (page >= 1, 1 <= limit <= 100).
    #[test]
    fn pagination_params_valides_et_bornes() {
        // défauts
        assert_eq!(PaginationParams::default().validated().unwrap(), (1, 20));
        // valides
        assert_eq!(
            PaginationParams {
                page: Some(3),
                limit: Some(100)
            }
            .validated()
            .unwrap(),
            (3, 100)
        );
        // invalides -> Err (400 côté handler)
        for (p, l) in [
            (Some(0), None),
            (Some(-5), None),
            (None, Some(0)),
            (None, Some(101)),
            (None, Some(-1)),
        ] {
            assert!(
                PaginationParams { page: p, limit: l }.validated().is_err(),
                "accepté à tort : page={p:?} limit={l:?}"
            );
        }
    }

    #[test]
    fn pagination_compute_et_paginate_slice_reelles() {
        let items: Vec<i32> = (1..=45).collect();
        let (page1, meta1) = paginate_slice(&items, 1, 20);
        assert_eq!(page1.len(), 20);
        assert_eq!(meta1.total_items, 45);
        assert_eq!(meta1.total, 3);
        assert!(meta1.has_next && !meta1.has_previous);

        let (page3, meta3) = paginate_slice(&items, 3, 20);
        assert_eq!(page3, vec![41, 42, 43, 44, 45]);
        assert!(!meta3.has_next && meta3.has_previous);

        // page hors bornes -> liste vide, has_next false
        let (vide, meta_vide) = paginate_slice(&items, 99, 20);
        assert!(vide.is_empty());
        assert!(!meta_vide.has_next);

        // liste vide
        let (rien, meta_rien) = paginate_slice::<i32>(&[], 1, 20);
        assert!(rien.is_empty());
        assert_eq!(meta_rien.total, 0);
        assert_eq!(meta_rien.total_items, 0);
    }

    /// Issue #47 : un champ `Option` avec `serde(with)` doit rester
    /// optionnel dans le JSON (champ absent = None, pas un 400
    /// « missing field »).
    #[test]
    fn champs_option_avec_serde_with_restent_optionnels() {
        // CreatePlayerRequest sans license_date -> None.
        let player: CreatePlayerRequest = serde_json::from_value(serde_json::json!({
            "first_name": "Jean",
            "last_name": "Test",
            "email": "jean.test@example.fr",
            "birth_date": "1990-05-05T00:00:00Z",
            "nationality": "FR",
            "dominant_hand": "right",
            "category": "senior",
            "club_id": Uuid::nil(),
            "license_number": null
        }))
        .expect("champ absent = None, pas d'erreur");
        assert!(player.license_date.is_none());

        // CreateCompetitionRequest sans les 4 dates -> None.
        let comp: CreateCompetitionRequest = serde_json::from_value(serde_json::json!({
            "name": "Coupe test",
            "code": null,
            "competition_type": "cup",
            "category": "triplette",
            "material": "fonte",
            "season": "2026-2027",
            "description": null,
            "location": null,
            "format": "knockout",
            "max_teams": 16,
            "fee": null,
            "is_public": true,
            "organizer_id": Uuid::nil()
        }))
        .expect("champs dates absents = None");
        assert!(comp.registration_start.is_none());
        assert!(comp.registration_end.is_none());
        assert!(comp.start_date.is_none());
        assert!(comp.end_date.is_none());

        // UpdateCompetitionRequest sans dates -> None ; avec null -> None aussi.
        let upd: UpdateCompetitionRequest = serde_json::from_value(serde_json::json!({
            "status": "registration"
        }))
        .expect("update partiel sans dates");
        assert!(upd.start_date.is_none());
        let upd_null: UpdateCompetitionRequest = serde_json::from_value(serde_json::json!({
            "start_date": null
        }))
        .expect("null explicite accepté");
        assert!(upd_null.start_date.is_none());
    }

    /// Issue #46 : `CreatePlayerRequest::validated` normalise et valide
    /// l'email comme à l'inscription (les joueurs n'avaient aucune validation).
    #[test]
    fn create_player_request_valide_l_email() {
        let req = |email: &str| CreatePlayerRequest {
            first_name: "Jean".to_string(),
            last_name: "Test".to_string(),
            email: email.to_string(),
            birth_date: OffsetDateTime::now_utc(),
            nationality: "FR".to_string(),
            dominant_hand: DominantHand::Right,
            category: "senior".to_string(),
            club_id: Uuid::nil(),
            license_number: None,
            license_date: None,
        };
        assert_eq!(
            req("  Jean.Test@Example.FR ").validated().unwrap(),
            "jean.test@example.fr"
        );
        for mauvais in ["pas-un-email", "a@b", "@example.fr", "a b@example.fr"] {
            assert!(
                req(mauvais).validated().is_err(),
                "accepté à tort : {mauvais}"
            );
        }
    }

    /// Issue #49 : validation métier de CreateChampionshipRequest (nom, saison,
    /// ligue requis, divisions non vide, total_journees > 0).
    #[test]
    fn create_championship_request_valide_les_regles() {
        let base = |name: &str, divisions: Vec<String>, tj: i32| CreateChampionshipRequest {
            name: name.to_string(),
            code: None,
            season: "2026-2027".to_string(),
            description: None,
            league: "Deux-Sèvres".to_string(),
            divisions,
            total_journees: tj,
            journee_duration: None,
            classification_rules: ClassificationRules {
                primary: ClassificationPrimary::Points,
                secondary: ClassificationSecondary::Diff,
                tertiary: ClassificationTertiary::PointsFor,
            },
            organizer_id: Uuid::nil(),
        };
        assert!(base("  Champ 79 ", vec!["D1".to_string()], 10)
            .validated()
            .is_ok());
        assert!(base("", vec!["D1".to_string()], 10).validated().is_err());
        assert!(base("X", vec![], 10).validated().is_err());
        assert!(base("X", vec!["D1".to_string()], 0).validated().is_err());
        assert!(base("X", vec!["D1".to_string()], -5).validated().is_err());
    }

    /// Issue #50 : CreateNewsRequest::validated refuse titre/contenu vides
    /// (après trim) et normalise.
    #[test]
    fn create_news_request_refuse_titre_ou_contenu_vide() {
        let req = |title: &str, content: &str| CreateNewsRequest {
            title: title.to_string(),
            excerpt: None,
            content: content.to_string(),
            image: None,
            category: "general".to_string(),
            published: false,
        };
        let ok = req("  Un titre  ", "  Du contenu  ").validated().unwrap();
        assert_eq!(ok.title, "Un titre");
        assert_eq!(ok.content, "Du contenu");
        assert!(req("", "contenu").validated().is_err());
        assert!(req("   ", "contenu").validated().is_err());
        assert!(req("titre", "").validated().is_err());
        assert!(req("titre", "  \n ").validated().is_err());
        assert!(req(&"x".repeat(201), "contenu").validated().is_err());
    }

    /// Issue #41 : validation stricte de l'email à l'inscription
    /// (avant : split('@') maison acceptait `xss<script>@example.com`).
    #[test]
    fn register_request_rejette_les_emails_invalides() {
        let base = |email: &str| RegisterRequest {
            email: email.to_string(),
            password: "Password123!".to_string(),
            first_name: "Jean".to_string(),
            last_name: "Dupont".to_string(),
        };
        for mauvais in [
            "xss<script>@example.com",
            "user @example.com", // espace
            "user@exam ple.com", // espace dans le domaine
            "user@ex	ample.com", // contrôle
            "user@example",      // pas de point dans le domaine
            "@example.com",      // partie locale vide
            "user@.com",         // domaine commençant par un point
            "user@example.",     // domaine finissant par un point
            "user@@example.com", // double @
            "user@example..com", // double point
        ] {
            assert!(
                base(mauvais).validated().is_err(),
                "accepté à tort : {mauvais:?}"
            );
        }
    }

    #[test]
    fn register_request_accepte_et_normalise_un_email_valide() {
        let r = RegisterRequest {
            email: "  Jean.DUPONT@Example.FR ".to_string(),
            password: "Password123!".to_string(),
            first_name: "Jean".to_string(),
            last_name: "Dupont".to_string(),
        };
        assert_eq!(r.validated().unwrap(), "jean.dupont@example.fr");
    }

    /// Issue #37 : MatchStatus doit se parser depuis sa forme snake_case et
    /// refuser toute autre valeur avec la liste des valeurs possibles.
    #[test]
    fn match_status_from_str_accepte_les_valeurs_connues() {
        for (texte, attendu) in [
            ("scheduled", MatchStatus::Scheduled),
            ("in_progress", MatchStatus::InProgress),
            ("completed", MatchStatus::Completed),
            ("postponed", MatchStatus::Postponed),
            ("cancelled", MatchStatus::Cancelled),
            ("disputed", MatchStatus::Disputed),
        ] {
            assert_eq!(texte.parse::<MatchStatus>(), Ok(attendu));
            assert_eq!(attendu.as_str(), texte);
        }
    }

    #[test]
    fn match_status_from_str_refuse_un_statut_inconnu_avec_les_valeurs_possibles() {
        let err = "foobar".parse::<MatchStatus>().unwrap_err();
        assert!(err.contains("foobar"), "{err}");
        for v in [
            "scheduled",
            "in_progress",
            "completed",
            "postponed",
            "cancelled",
            "disputed",
        ] {
            assert!(err.contains(v), "valeurs possibles manquantes dans : {err}");
        }
    }

    #[test]
    fn la_hierarchie_des_roles_est_strictement_croissante() {
        // Fan < Joueur < Club < Federation < SuperAdmin
        assert!(UserRole::Fan < UserRole::Joueur);
        assert!(UserRole::Joueur < UserRole::Club);
        assert!(UserRole::Club < UserRole::Federation);
        assert!(UserRole::Federation < UserRole::SuperAdmin);
        assert_eq!(UserRole::Fan.rank(), 0);
        assert_eq!(UserRole::SuperAdmin.rank(), 4);
        assert_eq!(UserRole::ALL.len(), 5);
    }

    #[test]
    fn at_least_reflete_la_hierarchie() {
        assert!(UserRole::SuperAdmin.at_least(UserRole::Fan));
        assert!(UserRole::SuperAdmin.at_least(UserRole::SuperAdmin));
        assert!(UserRole::Club.at_least(UserRole::Joueur));
        assert!(!UserRole::Fan.at_least(UserRole::Joueur));
        assert!(!UserRole::Federation.at_least(UserRole::SuperAdmin));
    }

    #[test]
    fn seul_le_super_admin_est_super_admin() {
        assert!(UserRole::SuperAdmin.is_super_admin());
        for role in [
            UserRole::Fan,
            UserRole::Joueur,
            UserRole::Club,
            UserRole::Federation,
        ] {
            assert!(!role.is_super_admin());
        }
    }

    #[test]
    fn les_roles_se_serialisent_en_snake_case() {
        assert_eq!(
            serde_json::to_string(&UserRole::SuperAdmin).expect("serialize"),
            "\"super_admin\""
        );
        assert_eq!(
            serde_json::to_string(&UserRole::Joueur).expect("serialize"),
            "\"joueur\""
        );
        let back: UserRole = serde_json::from_str("\"federation\"").expect("deserialize");
        assert_eq!(back, UserRole::Federation);
    }

    #[test]
    fn division_json_round_trip() {
        let division = Division {
            id: Uuid::new_v4(),
            name: "D1".to_string(),
            league: "Deux-Sèvres".to_string(),
            season: "2026-2027".to_string(),
            position: 1,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        let json = serde_json::to_string(&division).expect("serialize");
        let back: Division = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(back, division);
        assert_eq!(back.name, "D1");
        assert_eq!(back.league, "Deux-Sèvres");
    }

    #[test]
    fn create_division_request_normalizes_name() {
        let req = CreateDivisionRequest {
            name: " d4 ".to_string(),
            league: " Deux-Sèvres ".to_string(),
            season: " 2026-2027 ".to_string(),
        };

        let (name, league, season) = req.validated().expect("valid");

        assert_eq!(name, "D4");
        assert_eq!(league, "Deux-Sèvres");
        assert_eq!(season, "2026-2027");
    }

    #[test]
    fn create_division_request_rejects_empty_name() {
        let req = CreateDivisionRequest {
            name: "   ".to_string(),
            league: "Deux-Sèvres".to_string(),
            season: "2026-2027".to_string(),
        };

        assert!(req.validated().is_err());
    }

    #[test]
    fn create_division_request_rejects_invalid_name() {
        let req = CreateDivisionRequest {
            name: "D!@#".to_string(),
            league: "Deux-Sèvres".to_string(),
            season: "2026-2027".to_string(),
        };

        assert!(req.validated().is_err());
    }

    #[test]
    fn create_division_request_requires_league_and_season() {
        let req = CreateDivisionRequest {
            name: "D1".to_string(),
            league: " ".to_string(),
            season: "2026-2027".to_string(),
        };
        assert!(req.validated().is_err());

        let req = CreateDivisionRequest {
            name: "D1".to_string(),
            league: "Deux-Sèvres".to_string(),
            season: "".to_string(),
        };
        assert!(req.validated().is_err());
    }

    fn valid_register_request() -> RegisterRequest {
        RegisterRequest {
            email: "Jean.DUPONT@Example.fr".to_string(),
            password: "motdepasse-solide".to_string(),
            first_name: "Jean".to_string(),
            last_name: "Dupont".to_string(),
        }
    }

    #[test]
    fn register_request_ignore_les_champs_club_id_et_license_forces() {
        // Issue #33 : un client ne peut pas choisir son club à l'inscription.
        // Les clés inconnues sont ignorées (pas d'erreur 400 pour rester
        // rétrocompatible), elles n'existent tout simplement plus sur le type.
        let json = serde_json::json!({
            "email": "jean@example.fr",
            "password": "motdepasse-solide",
            "first_name": "Jean",
            "last_name": "Dupont",
            "club_id": "e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb",
            "license_number": "79-99999"
        });
        let req: RegisterRequest = serde_json::from_value(json).expect("désérialisation");
        assert_eq!(req.email, "jean@example.fr");
    }

    #[test]
    fn update_user_role_request_club_id_et_license_optionnels() {
        let minimal: UpdateUserRoleRequest =
            serde_json::from_str(r#"{"role":"club"}"#).expect("sans club_id");
        assert_eq!(minimal.club_id, None);
        assert_eq!(minimal.license_number, None);
        let complet: UpdateUserRoleRequest = serde_json::from_str(
            r#"{"role":"club","club_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb","license_number":"79-12345"}"#,
        )
        .expect("avec club_id");
        assert!(complet.club_id.is_some());
        assert_eq!(complet.license_number.as_deref(), Some("79-12345"));
    }

    #[test]
    fn register_request_normalizes_email_and_accepts_valid_input() {
        let email = valid_register_request().validated().expect("valid");
        assert_eq!(email, "jean.dupont@example.fr");
    }

    #[test]
    fn register_request_rejects_invalid_emails() {
        for email in [
            "pas-un-email",
            "@domaine.fr",
            "jean@",
            "jean@domaine",
            "jean@.fr",
        ] {
            let mut req = valid_register_request();
            req.email = email.to_string();
            assert!(req.validated().is_err(), "email rejeté attendu : {email}");
        }
    }

    #[test]
    fn register_request_rejects_short_password_and_empty_names() {
        let mut req = valid_register_request();
        req.password = "court".to_string();
        assert!(req.validated().is_err());

        let mut req = valid_register_request();
        req.first_name = "  ".to_string();
        assert!(req.validated().is_err());
    }

    #[test]
    fn auth_response_json_round_trip() {
        let response = AuthResponse {
            token: AuthToken {
                access_token: "access".to_string(),
                refresh_token: "refresh".to_string(),
                expires_in: 86400,
                token_type: "Bearer".to_string(),
            },
            user: UserProfile {
                id: Uuid::new_v4(),
                email: "jean.dupont@example.fr".to_string(),
                username: None,
                first_name: "Jean".to_string(),
                last_name: "Dupont".to_string(),
                role: UserRole::Joueur,
                club_id: None,
                license_number: Some("85-12345".to_string()),
                category: "senior".to_string(),
                status: UserStatus::Active,
                email_verified: false,
                created_at: OffsetDateTime::now_utc(),
            },
        };
        let json = serde_json::to_string(&response).expect("serialize");
        let back: AuthResponse = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, response);
        assert_eq!(back.user.role, UserRole::Joueur);
    }

    #[test]
    fn slugify_normalise_un_titre() {
        assert_eq!(
            slugify("Championnat de Vendée 2026-2027 !"),
            "championnat-de-vendee-2026-2027"
        );
        assert_eq!(
            slugify("  Coupe des Clubs 79 — édition été  "),
            "coupe-des-clubs-79-edition-ete"
        );
        assert_eq!(slugify("Équipe"), "equipe");
        assert_eq!(slugify("---"), "");
    }

    #[test]
    fn registration_status_serializes_snake_case() {
        let status = RegistrationStatus::Waitlist;
        assert_eq!(serde_json::to_string(&status).unwrap(), "\"waitlist\"");
        let back: RegistrationStatus = serde_json::from_str("\"confirmed\"").unwrap();
        assert_eq!(back, RegistrationStatus::Confirmed);
    }

    fn valid_admin_create_user() -> AdminCreateUserRequest {
        AdminCreateUserRequest {
            email: "  Jean.DUPONT@Example.FR ".to_string(),
            password: "Password123!".to_string(),
            first_name: "Jean".to_string(),
            last_name: "Dupont".to_string(),
            role: UserRole::Joueur,
            club_id: None,
            license_number: None,
            status: None,
        }
    }

    #[test]
    fn admin_create_user_request_valide_et_normalise() {
        let req = valid_admin_create_user();
        assert_eq!(req.validated().unwrap(), "jean.dupont@example.fr");
    }

    #[test]
    fn admin_create_user_request_rejette_email_invalide_ou_password_court() {
        let mut req = valid_admin_create_user();
        req.email = "pas-un-email".to_string();
        assert!(req.validated().is_err());

        let mut req = valid_admin_create_user();
        req.password = "court".to_string();
        assert!(req.validated().is_err());

        let mut req = valid_admin_create_user();
        req.first_name = "   ".to_string();
        assert!(req.validated().is_err());
    }

    #[test]
    fn admin_create_user_request_accepte_tous_les_roles() {
        for role in UserRole::ALL {
            let mut req = valid_admin_create_user();
            req.role = role;
            assert!(req.validated().is_ok(), "rôle {role:?} refusé à tort");
        }
    }

    #[test]
    fn admin_update_user_request_valide_les_champs_fournis_seulement() {
        // vide = aucune validation, tout passe
        assert_eq!(AdminUpdateUserRequest::default().validated().unwrap(), None);

        let req = AdminUpdateUserRequest {
            email: Some(" Nouveau@Example.fr ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            req.validated().unwrap(),
            Some("nouveau@example.fr".to_string())
        );

        let req = AdminUpdateUserRequest {
            password: Some("court".to_string()),
            ..Default::default()
        };
        assert!(req.validated().is_err());

        let req = AdminUpdateUserRequest {
            last_name: Some("  ".to_string()),
            ..Default::default()
        };
        assert!(req.validated().is_err());
    }

    #[test]
    fn admin_update_user_request_distinguishes_absent_null_et_valeur_pour_club_id() {
        // absent -> None (inchangé)
        let req: AdminUpdateUserRequest = serde_json::from_str(r#"{"first_name":"Jean"}"#).unwrap();
        assert_eq!(req.club_id, None);
        // null -> Some(None) (effacé)
        let req: AdminUpdateUserRequest = serde_json::from_str(r#"{"club_id":null}"#).unwrap();
        assert_eq!(req.club_id, Some(None));
        // uuid -> Some(Some(id))
        let req: AdminUpdateUserRequest =
            serde_json::from_str(r#"{"club_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb"}"#).unwrap();
        assert_eq!(
            req.club_id,
            Some(Some(
                Uuid::parse_str("e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb").unwrap()
            ))
        );
    }

    #[test]
    fn create_federation_request_derive_le_slug_du_nom() {
        let req = CreateFederationRequest {
            name: "  Comité Départemental 79 ".to_string(),
            slug: String::new(),
            description: None,
        };
        let (name, slug) = req.validated().unwrap();
        assert_eq!(name, "Comité Départemental 79");
        assert_eq!(slug, "comite-departemental-79");
    }

    #[test]
    fn create_federation_request_normalise_le_slug_fourni_et_rejette_le_nom_vide() {
        let req = CreateFederationRequest {
            name: "FNSMR".to_string(),
            slug: "  Federation Nationale ! ".to_string(),
            description: Some("desc".to_string()),
        };
        assert_eq!(req.validated().unwrap().1, "federation-nationale");

        let req = CreateFederationRequest {
            name: "   ".to_string(),
            slug: "x".to_string(),
            description: None,
        };
        assert!(req.validated().is_err());
    }

    #[test]
    fn update_federation_request_valide_le_slug_si_fourni() {
        let req: UpdateFederationRequest = serde_json::from_str(r#"{"slug":"CDSP 79"}"#).unwrap();
        assert_eq!(req.validated().unwrap(), Some("cdsp-79".to_string()));

        let req: UpdateFederationRequest = serde_json::from_str(r#"{"name":"CDSP"}"#).unwrap();
        assert_eq!(req.validated().unwrap(), None);

        let req: UpdateFederationRequest = serde_json::from_str(r#"{"slug":"!!!"}"#).unwrap();
        assert!(req.validated().is_err());
    }

    #[test]
    fn update_division_request_normalise_le_nom_en_majuscules() {
        let req: UpdateDivisionRequest =
            serde_json::from_str(r#"{"name":" d4 ","season":" 2027-2028 "}"#).unwrap();
        let (name, league, season) = req.validated().unwrap();
        assert_eq!(name, Some("D4".to_string()));
        assert_eq!(league, None);
        assert_eq!(season, Some("2027-2028".to_string()));

        let req: UpdateDivisionRequest = serde_json::from_str(r#"{"name":"D!"}"#).unwrap();
        assert!(req.validated().is_err());

        let req: UpdateDivisionRequest = serde_json::from_str(r#"{"league":"  "}"#).unwrap();
        assert!(req.validated().is_err());
    }
    #[test]
    fn tous_les_enums_metier_ont_as_str_from_str_et_serde_coherents() {
        macro_rules! check {
            ($ty:ty) => {{
                assert!(!<$ty>::ALL.is_empty(), "{} vide", stringify!($ty));
                for v in <$ty>::ALL {
                    let s = v.as_str();
                    assert_eq!(s.parse::<$ty>(), Ok(v.clone()), "round-trip {s}");
                    assert_eq!(
                        serde_json::to_string(v).unwrap(),
                        format!("\"{s}\""),
                        "serde snake_case de {}",
                        stringify!($ty)
                    );
                }
            }};
        }
        check!(DominantHand);
        check!(ClubStatus);
        check!(PlayerStatus);
        check!(LicenseStatus);
        check!(TeamStatus);
        check!(CompetitionType);
        check!(CompetitionCategory);
        check!(CompetitionMaterial);
        check!(CompetitionStatus);
        check!(CompetitionFormat);
        check!(PointsType);
        check!(MatchWinner);
        check!(TeamMemberRole);
        check!(RegistrationStatus);
        check!(AvailabilityStatus);
        check!(ClassificationPrimary);
        check!(ClassificationSecondary);
        check!(ClassificationTertiary);
    }
}
