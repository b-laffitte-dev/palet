//! Types match (feuille de match incluse), disponibilités et DTOs associées.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, Timestamped};
use crate::competition::CompetitionType;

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
