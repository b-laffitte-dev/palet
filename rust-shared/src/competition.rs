//! Types compétition (championnat/tournoi/coupe/amical), événements et inscriptions.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, Timestamped};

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
