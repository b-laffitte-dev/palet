//! Types équipe, effectifs (membres) et DTOs associées.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, Timestamped};
use crate::player::Player;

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
