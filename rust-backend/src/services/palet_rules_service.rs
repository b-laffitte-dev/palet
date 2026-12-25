//! Palet Vendéen Rules Service - Business logic for Palet rules
//!
//! Fonctions pures de validation du cycle de vie des matchs (issue #35),
//! appelées par les handlers avant toute écriture.

use palet_shared::{Match, MatchStatus, MatchWinner, UpdateMatchRequest};
use uuid::Uuid;

// ============================================
// PALET RULES ERROR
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
// RÈGLES DE SCORE PALET VENDÉEN (logique pure partagée)
// ============================================

/// Cible de points selon la phase : 15 en finale (« final » / « la balle »),
/// 13 sinon. En Palet Vendéen, les matchs normaux se jouent en 13 points et
/// les finales (la balle) en 15 points.
fn phase_points_target(phase: Option<&str>) -> i32 {
    if let Some(phase) = phase {
        let phase_lower = phase.to_lowercase();
        if phase_lower.contains("final") || phase_lower.contains("balle") {
            return 15;
        }
    }

    // Default to 13 points
    13
}

/// Validation d'un score de manche selon les règles Palet Vendéen :
/// scores non négatifs, 6 maximum par équipe (doublette), total ≤ 6.
/// En Palet Vendéen une manche a un vainqueur, mais les égalités sont
/// tolérées en base pour flexibilité.
fn validate_manche_score(team1_score: i32, team2_score: i32) -> Result<(), PaletRulesError> {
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

/// Un match est terminé dès qu'une équipe atteint la cible de points.
fn is_match_completed(team1_score: i32, team2_score: i32, best_of: i32) -> bool {
    team1_score >= best_of || team2_score >= best_of
}

/// Vainqueur d'après les scores cumulés (`None` en cas d'égalité).
fn determine_match_winner(team1_score: i32, team2_score: i32) -> Option<MatchWinner> {
    if team1_score > team2_score {
        Some(MatchWinner::Team1)
    } else if team2_score > team1_score {
        Some(MatchWinner::Team2)
    } else {
        None // Draw
    }
}

// ============================================
// VALIDATION DU CYCLE DE VIE DES MATCHS (issue #35)
// Fonctions pures appelées par les handlers avant toute écriture.
// ============================================

/// Cible de points du match : `best_of` si renseigné, sinon règle par phase
/// (13 points, 15 en finale « la balle »).
pub fn match_points_target(m: &Match) -> i32 {
    m.best_of
        .unwrap_or_else(|| phase_points_target(m.phase.as_deref()))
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
    validate_manche_score(team1, team2)?;
    let target = match_points_target(m);
    let (c1, c2) = current_totals(m);
    if is_match_completed(c1, c2, target) {
        return Err(PaletRulesError::RuleViolation(format!(
            "La cible ({target}) est déjà atteinte ({c1}-{c2}) : clôturez le match"
        )));
    }
    Ok(())
}

/// Validation de la clôture d'un match (issue #35) : match en cours, cible
/// atteinte, vainqueur cohérent avec le score.
pub fn validate_complete(m: &Match, winner: MatchWinner) -> Result<(), PaletRulesError> {
    if m.status != MatchStatus::InProgress {
        return Err(PaletRulesError::RuleViolation(
            "Seul un match en cours peut être terminé".to_string(),
        ));
    }
    let target = match_points_target(m);
    let (c1, c2) = current_totals(m);
    if !is_match_completed(c1, c2, target) {
        return Err(PaletRulesError::RuleViolation(format!(
            "La cible ({target}) n'est pas atteinte ({c1}-{c2})"
        )));
    }
    let attendu = determine_match_winner(c1, c2);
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
        if req.status == Some(MatchStatus::Completed) && !is_match_completed(t1, t2, target) {
            return Err(PaletRulesError::RuleViolation(format!(
                "Match terminé sans la cible atteinte ({t1}-{t2}, cible {target})"
            )));
        }
        if let Some(w) = req.winner.clone() {
            let attendu = determine_match_winner(t1, t2);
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
