//! Types joueur (licencié) et requête de création.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, Timestamped};
use crate::user::DominantHand;
use crate::validation::is_valid_email;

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
