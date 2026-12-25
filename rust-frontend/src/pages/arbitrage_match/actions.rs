//! Logique pure de la page `arbitrage_match.rs`, extraite pour être testable
//! unitairement sans runtime Dioxus :
//!
//! - [`MatchAction`] et [`MatchAction::success_message`] : les actions arbitre
//!   et le message de succès affiché dans le feedback ;
//! - [`score_line`] : la ligne de score affichée ;
//! - [`parse_manche_scores`] : le parsing des scores d'une manche saisis dans
//!   le formulaire ;
//! - [`player_display_name`] : le nom affichable d'un joueur (repli sur
//!   l'identifiant tronqué).
//!
//! Les règles (messages, formats, replis) sont strictement celles du code
//! historique de la page.

use palet_shared::Player;
use uuid::Uuid;

/// Action arbitre déclenchée depuis l'UI.
#[derive(Debug, Clone, PartialEq)]
pub enum MatchAction {
    Start(Uuid),
    Manche(Uuid, i32, i32, i32),
    Complete(Uuid, String),
    Verify(Uuid),
    Unverify(Uuid),
}

impl MatchAction {
    /// Message de succès affiché dans le feedback après l'action.
    #[must_use]
    pub fn success_message(&self) -> String {
        match self {
            MatchAction::Start(_) => "Match démarré".to_string(),
            MatchAction::Manche(_, t1, t2, _) => format!("Manche enregistrée : {t1} - {t2}"),
            MatchAction::Complete(_, _) => "Match terminé".to_string(),
            MatchAction::Verify(_) => "Résultat vérifié".to_string(),
            MatchAction::Unverify(_) => "Vérification annulée".to_string(),
        }
    }
}

/// Ligne de score affichée (« 3 - 1 »), « — » tant que les deux scores ne
/// sont pas connus.
#[must_use]
pub fn score_line(team1_score: Option<i32>, team2_score: Option<i32>) -> String {
    match (team1_score, team2_score) {
        (Some(a), Some(b)) => format!("{a} - {b}"),
        _ => "—".to_string(),
    }
}

/// Parse les scores d'une manche saisis dans le formulaire ; `None` si l'un
/// des deux n'est pas un entier. Pas de trim (comportement historique :
/// `" 3"` est refusé).
#[must_use]
pub fn parse_manche_scores(s1: &str, s2: &str) -> Option<(i32, i32)> {
    match (s1.parse::<i32>(), s2.parse::<i32>()) {
        (Ok(t1), Ok(t2)) => Some((t1, t2)),
        _ => None,
    }
}

/// Nom affichable d'un joueur : son nom complet, ou les 8 premiers
/// caractères de son identifiant en repli.
#[must_use]
pub fn player_display_name(players: &[Player], player_id: &Uuid) -> String {
    players
        .iter()
        .find(|p| &p.id == player_id)
        .map(|p| p.full_name.clone())
        .unwrap_or_else(|| player_id.to_string().chars().take(8).collect())
}

#[cfg(test)]
mod tests;
