//! Types club et DTOs associées (création, mise à jour, divisions du club).

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, SocialLinks, Timestamped};
use crate::division::Division;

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
