//! Palet Vendéen Rules Service - Business logic for Palet rules
//!
//! This module provides the specific business logic for Palet Vendéen rules.
//! It implements the TDD harness requirements for Palet-specific functionality.

use async_trait::async_trait;
use palet_shared::{
    Championship, CompetitionType, Match, MatchStatus, MatchWinner, UpdateMatchRequest,
};
use uuid::Uuid;

// ============================================
// PALET RULES SERVICE TRAIT (Interface)
// ============================================

/// Trait defining the interface for Palet Vendéen rules service
#[async_trait]
pub trait PaletRulesService {
    // Match Rules
    /// Check if a match should be played to 13 or 15 points
    fn get_match_points_target(
        &self,
        competition_type: CompetitionType,
        phase: Option<String>,
    ) -> i32;

    /// Validate a manche score according to Palet Vendéen rules
    fn validate_manche_score(
        &self,
        team1_score: i32,
        team2_score: i32,
        manche_number: i32,
    ) -> Result<(), PaletRulesError>;

    /// Calculate the winner of a manche
    fn calculate_manche_winner(&self, team1_score: i32, team2_score: i32) -> Option<MatchWinner>;

    /// Check if a match is completed based on scores
    fn is_match_completed(&self, team1_score: i32, team2_score: i32, best_of: i32) -> bool;

    /// Determine the winner of a completed match
    fn determine_match_winner(&self, team1_score: i32, team2_score: i32) -> Option<MatchWinner>;

    // Championship Rules
    /// Get the classification rules for a Palet Vendéen championship
    fn get_championship_classification_rules(&self) -> palet_shared::ClassificationRules;

    /// Calculate team classification based on Palet Vendéen rules
    fn calculate_team_classification(
        &self,
        teams: Vec<palet_shared::ChampionshipTeam>,
    ) -> Vec<palet_shared::ChampionshipTeam>;

    // Scoring Rules
    /// Calculate points for a win in championship
    fn get_win_points(&self) -> i32;

    /// Calculate points for a draw in championship
    fn get_draw_points(&self) -> i32;

    /// Calculate points for a loss in championship
    fn get_loss_points(&self) -> i32;

    /// Calculate team stats based on match results
    fn calculate_team_stats(&self, matches: Vec<Match>, team_id: Uuid) -> palet_shared::TeamStats;

    // Validation Rules
    /// Validate that a championship follows Palet Vendéen rules
    fn validate_championship_rules(
        &self,
        championship: &Championship,
    ) -> Result<(), PaletRulesError>;

    /// Validate that a match follows Palet Vendéen rules
    fn validate_match_rules(&self, match_obj: &Match) -> Result<(), PaletRulesError>;
}

// ============================================
// PALET RULES SERVICE ERROR
// ============================================

/// Error type for Palet rules service operations
#[derive(Debug, thiserror::Error)]
pub enum PaletRulesError {
    #[error("Rule violation: {0}")]
    RuleViolation(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Invalid score: {0}")]
    InvalidScore(String),
}

// ============================================
// PALET RULES SERVICE (Implementation)
// ============================================

/// Service implementation for Palet Vendéen rules
#[derive(Clone, Default)]
pub struct PaletRulesServiceImpl;

impl PaletRulesServiceImpl {
    /// Create a new PaletRulesServiceImpl
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PaletRulesService for PaletRulesServiceImpl {
    fn get_match_points_target(
        &self,
        _competition_type: CompetitionType,
        phase: Option<String>,
    ) -> i32 {
        // In Palet Vendéen:
        // - Normal matches: 13 points
        // - Finals (la balle): 15 points
        if let Some(phase) = phase {
            let phase_lower = phase.to_lowercase();
            if phase_lower.contains("final") || phase_lower.contains("balle") {
                return 15;
            }
        }

        // Default to 13 points
        13
    }

    fn validate_manche_score(
        &self,
        team1_score: i32,
        team2_score: i32,
        _manche_number: i32,
    ) -> Result<(), PaletRulesError> {
        // Validate scores are non-negative
        if team1_score < 0 || team2_score < 0 {
            return Err(PaletRulesError::InvalidScore(
                "Scores cannot be negative".to_string(),
            ));
        }

        // Validate scores are within valid range
        // In Palet Vendéen, maximum score per manche depends on the format:
        // - Doublette (2 players): max 6 points per manche
        // - Triplette (3 players): max 9 points per manche
        // For now, we use 6 as the maximum (most common)
        if team1_score > 6 || team2_score > 6 {
            return Err(PaletRulesError::InvalidScore(format!(
                "Scores cannot exceed 6 per manche (got {} and {})",
                team1_score, team2_score
            )));
        }

        // In Palet Vendéen, a manche must have a winner (no draws)
        // However, we allow draws in the database for flexibility
        // The business logic will handle the winner determination

        // Validate total score doesn't exceed match target
        let total_score = team1_score + team2_score;
        if total_score > 6 {
            return Err(PaletRulesError::InvalidScore(format!(
                "Total score per manche cannot exceed 6 (got {})",
                total_score
            )));
        }

        Ok(())
    }

    fn calculate_manche_winner(&self, team1_score: i32, team2_score: i32) -> Option<MatchWinner> {
        if team1_score > team2_score {
            Some(MatchWinner::Team1)
        } else if team2_score > team1_score {
            Some(MatchWinner::Team2)
        } else {
            None // Draw (shouldn't happen in Palet, but possible in database)
        }
    }

    fn is_match_completed(&self, team1_score: i32, team2_score: i32, best_of: i32) -> bool {
        team1_score >= best_of || team2_score >= best_of
    }

    fn determine_match_winner(&self, team1_score: i32, team2_score: i32) -> Option<MatchWinner> {
        if team1_score > team2_score {
            Some(MatchWinner::Team1)
        } else if team2_score > team1_score {
            Some(MatchWinner::Team2)
        } else {
            None // Draw
        }
    }

    fn get_championship_classification_rules(&self) -> palet_shared::ClassificationRules {
        // Palet Vendéen standard classification rules:
        // 1. Points (descending)
        // 2. Diff (goal difference, descending)
        // 3. Points For (Bp - bons points, descending)
        palet_shared::ClassificationRules {
            primary: palet_shared::ClassificationPrimary::Points,
            secondary: palet_shared::ClassificationSecondary::Diff,
            tertiary: palet_shared::ClassificationTertiary::PointsFor,
        }
    }

    fn calculate_team_classification(
        &self,
        mut teams: Vec<palet_shared::ChampionshipTeam>,
    ) -> Vec<palet_shared::ChampionshipTeam> {
        // Sort teams based on Palet Vendéen classification rules
        teams.sort_by(|a, b| {
            // Primary: Points (descending)
            b.stats
                .points
                .cmp(&a.stats.points)
                // Secondary: Diff (descending)
                .then_with(|| b.stats.diff.cmp(&a.stats.diff))
                // Tertiary: Points For (descending)
                .then_with(|| b.stats.points_for.cmp(&a.stats.points_for))
        });

        // Update positions
        for (index, team) in teams.iter_mut().enumerate() {
            team.position = (index + 1) as i32;
        }

        teams
    }

    fn get_win_points(&self) -> i32 {
        // Standard Palet Vendéen: 3 points for a win
        3
    }

    fn get_draw_points(&self) -> i32 {
        // Standard Palet Vendéen: 1 point for a draw
        1
    }

    fn get_loss_points(&self) -> i32 {
        // Standard Palet Vendéen: 0 points for a loss
        0
    }

    fn calculate_team_stats(&self, matches: Vec<Match>, team_id: Uuid) -> palet_shared::TeamStats {
        let mut matches_played = 0;
        let mut wins = 0;
        let mut draws = 0;
        let mut losses = 0;
        let mut points_for = 0;
        let mut points_against = 0;

        for match_obj in matches {
            // Check if this team is in the match
            let is_team1 = match_obj.team1_id == team_id;
            let is_team2 = match_obj.team2_id == team_id;

            if !is_team1 && !is_team2 {
                continue; // Team not in this match
            }

            matches_played += 1;

            if let (Some(team1_score), Some(team2_score)) =
                (match_obj.team1_score, match_obj.team2_score)
            {
                if is_team1 {
                    points_for += team1_score;
                    points_against += team2_score;

                    if team1_score > team2_score {
                        wins += 1;
                    } else if team1_score < team2_score {
                        losses += 1;
                    } else {
                        draws += 1;
                    }
                } else if is_team2 {
                    points_for += team2_score;
                    points_against += team1_score;

                    if team2_score > team1_score {
                        wins += 1;
                    } else if team2_score < team1_score {
                        losses += 1;
                    } else {
                        draws += 1;
                    }
                }
            }
        }

        let diff = points_for - points_against;
        let points = wins * self.get_win_points() + draws * self.get_draw_points();
        let win_rate = if matches_played > 0 {
            wins as f64 / matches_played as f64
        } else {
            0.0
        };

        palet_shared::TeamStats {
            matches: matches_played,
            wins,
            draws,
            losses,
            points_for,
            points_against,
            diff,
            points,
            win_rate,
        }
    }

    fn validate_championship_rules(
        &self,
        championship: &Championship,
    ) -> Result<(), PaletRulesError> {
        // Validate classification rules
        let expected_rules = self.get_championship_classification_rules();

        if championship.classification_rules.primary != expected_rules.primary {
            return Err(PaletRulesError::RuleViolation(format!(
                "Invalid primary classification rule: expected {:?}, got {:?}",
                expected_rules.primary, championship.classification_rules.primary
            )));
        }

        if championship.classification_rules.secondary != expected_rules.secondary {
            return Err(PaletRulesError::RuleViolation(format!(
                "Invalid secondary classification rule: expected {:?}, got {:?}",
                expected_rules.secondary, championship.classification_rules.secondary
            )));
        }

        if championship.classification_rules.tertiary != expected_rules.tertiary {
            return Err(PaletRulesError::RuleViolation(format!(
                "Invalid tertiary classification rule: expected {:?}, got {:?}",
                expected_rules.tertiary, championship.classification_rules.tertiary
            )));
        }

        // Validate total journees
        if championship.total_journees <= 0 {
            return Err(PaletRulesError::ValidationError(
                "Championship must have at least one journee".to_string(),
            ));
        }

        // Validate divisions
        if championship.divisions.is_empty() {
            return Err(PaletRulesError::ValidationError(
                "Championship must have at least one division".to_string(),
            ));
        }

        Ok(())
    }

    fn validate_match_rules(&self, match_obj: &Match) -> Result<(), PaletRulesError> {
        // Validate best_of value
        if let Some(best_of) = match_obj.best_of {
            if best_of != 13 && best_of != 15 {
                return Err(PaletRulesError::RuleViolation(format!(
                    "Invalid best_of value for Palet Vendéen: expected 13 or 15, got {}",
                    best_of
                )));
            }
        }

        // Validate scores
        if let (Some(team1_score), Some(team2_score)) =
            (match_obj.team1_score, match_obj.team2_score)
        {
            if team1_score < 0 || team2_score < 0 {
                return Err(PaletRulesError::InvalidScore(
                    "Scores cannot be negative".to_string(),
                ));
            }

            // Check if match is completed but scores don't match best_of
            if match_obj.status == MatchStatus::Completed {
                let best_of = match_obj.best_of.unwrap_or(13);
                if team1_score < best_of && team2_score < best_of {
                    return Err(PaletRulesError::RuleViolation(
                        "Completed match must have at least one team reaching the best_of score"
                            .to_string(),
                    ));
                }
            }
        }

        // Validate manches
        if let Some(manches) = &match_obj.manches {
            for (index, manche) in manches.iter().enumerate() {
                self.validate_manche_score(manche.team1, manche.team2, (index + 1) as i32)?;
            }
        }

        Ok(())
    }
}

// ============================================
// VALIDATION DU CYCLE DE VIE DES MATCHS (issue #35)
// Fonctions pures appelées par les handlers avant toute écriture.
// ============================================

/// Cible de points du match : `best_of` si renseigné, sinon règle par phase
/// (13 points, 15 en finale « la balle »).
pub fn match_points_target(m: &Match) -> i32 {
    m.best_of.unwrap_or_else(|| {
        PaletRulesServiceImpl::new()
            .get_match_points_target(m.competition_type.clone(), m.phase.clone())
    })
}

/// Scores cumulés courants d'un match (current_scores, sinon somme des manches).
fn current_totals(m: &Match) -> (i32, i32) {
    if let Some(cs) = &m.current_scores {
        return (cs.team1, cs.team2);
    }
    let (t1, t2) = m
        .manches
        .clone()
        .unwrap_or_default()
        .iter()
        .fold((0, 0), |(a, b), mc| (a + mc.team1, b + mc.team2));
    (t1, t2)
}

/// Validation de la création d'un match (issue #35) :
/// une équipe ne joue pas contre elle-même, `best_of` vaut 13 ou 15.
pub fn validate_create_match(
    team1_id: Uuid,
    team2_id: Uuid,
    best_of: Option<i32>,
) -> Result<(), PaletRulesError> {
    if team1_id == team2_id {
        return Err(PaletRulesError::RuleViolation(
            "Une équipe ne peut pas jouer contre elle-même".to_string(),
        ));
    }
    if let Some(b) = best_of {
        if b != 13 && b != 15 {
            return Err(PaletRulesError::RuleViolation(format!(
                "best_of invalide : 13 ou 15 attendu, reçu {b}"
            )));
        }
    }
    Ok(())
}

/// Validation d'une manche (issue #35) : match en cours, numéro de manche
/// = courant + 1, scores conformes aux règles (0..=6 par équipe, total ≤ 6),
/// et cible pas déjà atteinte.
pub fn validate_manche(
    m: &Match,
    team1: i32,
    team2: i32,
    numero: i32,
) -> Result<(), PaletRulesError> {
    let rules = PaletRulesServiceImpl::new();
    if m.status != MatchStatus::InProgress {
        return Err(PaletRulesError::RuleViolation(
            "Seul un match en cours accepte des manches".to_string(),
        ));
    }
    let attendu = m.current_manche.unwrap_or(0) + 1;
    if numero != attendu {
        return Err(PaletRulesError::ValidationError(format!(
            "Numéro de manche attendu : {attendu}, reçu {numero}"
        )));
    }
    rules.validate_manche_score(team1, team2, numero)?;
    let target = match_points_target(m);
    let (c1, c2) = current_totals(m);
    if rules.is_match_completed(c1, c2, target) {
        return Err(PaletRulesError::RuleViolation(format!(
            "La cible ({target}) est déjà atteinte ({c1}-{c2}) : clôturez le match"
        )));
    }
    Ok(())
}

/// Validation de la clôture d'un match (issue #35) : match en cours, cible
/// atteinte, vainqueur cohérent avec le score.
pub fn validate_complete(m: &Match, winner: MatchWinner) -> Result<(), PaletRulesError> {
    let rules = PaletRulesServiceImpl::new();
    if m.status != MatchStatus::InProgress {
        return Err(PaletRulesError::RuleViolation(
            "Seul un match en cours peut être terminé".to_string(),
        ));
    }
    let target = match_points_target(m);
    let (c1, c2) = current_totals(m);
    if !rules.is_match_completed(c1, c2, target) {
        return Err(PaletRulesError::RuleViolation(format!(
            "La cible ({target}) n'est pas atteinte ({c1}-{c2})"
        )));
    }
    let attendu = rules.determine_match_winner(c1, c2);
    let ok = match (attendu, winner) {
        (Some(w), winner) => w == winner,
        (None, MatchWinner::Draw) => true, // score égal à la cible : match nul accepté
        _ => false,
    };
    if !ok {
        return Err(PaletRulesError::RuleViolation(format!(
            "Vainqueur incohérent avec le score {c1}-{c2}"
        )));
    }
    Ok(())
}

/// Validation d'un PUT /matchs/{id} (issue #35) : un match vérifié est
/// immutable ; un match terminé ne peut pas changer de statut ; scores bornés ;
/// vainqueur cohérent avec les scores.
pub fn validate_update(m: &Match, req: &UpdateMatchRequest) -> Result<(), PaletRulesError> {
    let rules = PaletRulesServiceImpl::new();
    if m.verified {
        return Err(PaletRulesError::RuleViolation(
            "Match vérifié : aucune modification possible".to_string(),
        ));
    }
    if m.status == MatchStatus::Completed {
        if let Some(s) = req.status {
            if s != MatchStatus::Completed {
                return Err(PaletRulesError::RuleViolation(
                    "Un match terminé ne peut pas changer de statut".to_string(),
                ));
            }
        }
    }
    for s in [req.team1_score, req.team2_score].into_iter().flatten() {
        if !(0..=15).contains(&s) {
            return Err(PaletRulesError::InvalidScore(format!(
                "Score hors bornes (0..=15) : {s}"
            )));
        }
    }
    // Cohérence vainqueur / scores quand l'un des deux est modifié.
    if req.winner.is_some() || req.status == Some(MatchStatus::Completed) {
        let t1 = req.team1_score.or(m.team1_score).unwrap_or(0);
        let t2 = req.team2_score.or(m.team2_score).unwrap_or(0);
        let target = match_points_target(m);
        if req.status == Some(MatchStatus::Completed) && !rules.is_match_completed(t1, t2, target) {
            return Err(PaletRulesError::RuleViolation(format!(
                "Match terminé sans la cible atteinte ({t1}-{t2}, cible {target})"
            )));
        }
        if let Some(w) = req.winner.clone() {
            let attendu = rules.determine_match_winner(t1, t2);
            let ok = match (attendu, w) {
                (Some(aw), w) => aw == w,
                (None, MatchWinner::Draw) => true,
                _ => false,
            };
            if !ok {
                return Err(PaletRulesError::RuleViolation(format!(
                    "Vainqueur incohérent avec le score {t1}-{t2}"
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
