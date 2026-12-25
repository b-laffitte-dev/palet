//! Types tournoi (phases, groupes, matchs) et requête de création.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::competition::{
    CompetitionCategory, CompetitionFormat, CompetitionMaterial, CompetitionStatus,
    CompetitionType, PointsType,
};
use crate::match_types::MatchStatus;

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
