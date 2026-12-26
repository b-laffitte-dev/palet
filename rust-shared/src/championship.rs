//! Types championnat (ligue), règles de classement et DTOs associées.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::competition::CompetitionStatus;
use crate::team::TeamStats;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Championship {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub season: String,
    pub description: Option<String>,
    /// Ligue de rattachement (colonne `league_id` → `leagues`).
    pub league_id: Uuid,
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

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateChampionshipRequest {
    pub name: String,
    pub code: Option<String>,
    pub season: String,
    pub description: Option<String>,
    /// Ligue de rattachement (doit désigner une ligue existante).
    pub league_id: Uuid,
    pub divisions: Vec<String>,
    pub total_journees: i32,
    pub journee_duration: Option<String>,
    pub classification_rules: ClassificationRules,
    pub organizer_id: Uuid,
}

impl CreateChampionshipRequest {
    /// Normalise (trim) et valide la requête (issue #49) : nom, saison et
    /// `divisions` non vide, `total_journees > 0`. `league_id` est un Uuid :
    /// sa validité référentielle est contrôlée par le service métier
    /// (ligue existante).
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
    pub league_id: Option<Uuid>,
    pub divisions: Option<Vec<String>>,
    pub total_journees: Option<i32>,
    pub journee_duration: Option<String>,
    pub classification_rules: Option<ClassificationRules>,
    pub status: Option<CompetitionStatus>,
    pub current_journee: Option<i32>,
    pub current_phase: Option<String>,
}
