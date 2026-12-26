//! Types match (feuille de match incluse), disponibilités et DTOs associées.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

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
    /// Parent championnat (NULL si le match appartient à un tournoi).
    /// Règle métier : exactement un des deux parents est renseigné.
    pub championship_id: Option<Uuid>,
    /// Parent tournoi/compétition événement (NULL si le match appartient à
    /// un championnat). Règle métier : exactement un des deux parents est
    /// renseigné.
    pub tournament_id: Option<Uuid>,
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

impl Match {
    /// Vrai si ce match appartient à un championnat.
    #[must_use]
    pub fn is_championship_match(&self) -> bool {
        self.championship_id.is_some()
    }

    /// Vrai si ce match appartient à un tournoi (compétition événement).
    #[must_use]
    pub fn is_tournament_match(&self) -> bool {
        self.tournament_id.is_some()
    }

    /// Identifiant du parent (championnat ou tournoi), quel que soit le type.
    #[must_use]
    pub fn parent_id(&self) -> Option<Uuid> {
        self.championship_id.or(self.tournament_id)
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
    /// Parent championnat (à renseigner OU `tournament_id`, pas les deux).
    pub championship_id: Option<Uuid>,
    /// Parent tournoi (à renseigner OU `championship_id`, pas les deux).
    pub tournament_id: Option<Uuid>,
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

impl CreateMatchRequest {
    /// Valide la règle métier « exactement un parent » (championnat OU
    /// tournoi). Retourne un message d'erreur pour un 400 si violée.
    pub fn validate_parent(&self) -> Result<(), String> {
        match (self.championship_id, self.tournament_id) {
            (Some(_), None) | (None, Some(_)) => Ok(()),
            (None, None) => Err(
                "Un match doit être lié à un championnat (championship_id) ou à un tournoi (tournament_id)"
                    .to_string(),
            ),
            (Some(_), Some(_)) => Err(
                "Un match ne peut pas être lié à la fois à un championnat et à un tournoi"
                    .to_string(),
            ),
        }
    }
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
