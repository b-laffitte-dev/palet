//! Logique pure de la feuille de match (`pages/match_sheet.rs`).
//!
//! Extraite de la page pour être testable unitairement sans runtime Dioxus :
//!
//! - [`empty_player`] / [`normalize_players`] : composition des 6 postes
//!   (P-1 à P-6) par équipe ;
//! - [`SheetFormValues`] : l'état du formulaire sous forme de données
//!   simples (les signaux de la page sont lus/écrits depuis cette structure) ;
//! - [`initial_form_values`] : initialisation du formulaire depuis le match
//!   et la feuille existante (replis feuille → match → valeur vide) ;
//! - [`build_upsert_request`] : construction de la requête
//!   `UpsertMatchSheetRequest` envoyée à l'API.
//!
//! Les règles métier (replis, conversions) sont strictement celles du code
//! historique de la page.

use crate::utils::forms::empty_to_none;
use palet_shared::{Match, MatchSheet, MatchSheetPlayer, UpsertMatchSheetRequest};
use time::OffsetDateTime;
use uuid::Uuid;

/// Nombre de postes joueur par équipe sur la feuille (P-1 à P-6).
pub const NB_POSTES: i32 = 6;

/// Crée un joueur vide pour un poste donné.
fn empty_player(position: i32) -> MatchSheetPlayer {
    MatchSheetPlayer {
        position,
        player_id: None,
        nom_prenom: String::new(),
        licence: None,
        jeune: false,
        points_marques: None,
        points_encaisses: None,
    }
}

/// Complète une liste de joueurs à 6 postes (P-1 à P-6) : les joueurs sont
/// placés à leur position, les postes manquants sont vides, les positions
/// hors limites sont ignorées (en cas de doublon, le dernier gagne).
#[must_use]
pub fn normalize_players(players: &[MatchSheetPlayer]) -> Vec<MatchSheetPlayer> {
    let mut result: Vec<MatchSheetPlayer> = (1..=NB_POSTES).map(empty_player).collect();
    for p in players {
        if p.position >= 1 && p.position <= NB_POSTES {
            let idx = (p.position - 1) as usize;
            result[idx] = p.clone();
        }
    }
    result
}

/// État du formulaire de la feuille de match (champs texte bruts + joueurs).
///
/// Les nombres (`journee`, `score_a`, …) restent des `String` : la conversion
/// en `i32` se fait à la construction de la requête ([`build_upsert_request`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SheetFormValues {
    pub championnat: String,
    pub division: String,
    pub journee: String,
    pub heure_debut: String,
    pub heure_fin: String,
    pub temps_match: String,
    pub lieu: String,
    pub nom_resp_a: String,
    pub nom_resp_b: String,
    pub score_a: String,
    pub score_b: String,
    pub plaque: String,
    pub exempts_a: String,
    pub exempts_b: String,
    pub remarques: String,
    pub joueurs_a: Vec<MatchSheetPlayer>,
    pub joueurs_b: Vec<MatchSheetPlayer>,
}

/// Valeurs initiales du formulaire : la feuille existante est prioritaire,
/// avec repli sur le match puis sur la chaîne vide.
///
/// Replis sur le match uniquement pour `journee`, `heure_debut` (heure du
/// match), `temps_match` (durée), `lieu` et les scores — les autres champs
/// (heure de fin, plaque, exempts, responsables, remarques) ne viennent que
/// de la feuille.
#[must_use]
pub fn initial_form_values(m: &Match, sheet: Option<&MatchSheet>) -> SheetFormValues {
    SheetFormValues {
        championnat: sheet
            .and_then(|s| s.championnat.clone())
            .unwrap_or_default(),
        division: sheet.and_then(|s| s.division.clone()).unwrap_or_default(),
        journee: sheet
            .and_then(|s| s.journee)
            .or(m.journee)
            .map(|j| j.to_string())
            .unwrap_or_default(),
        heure_debut: sheet
            .and_then(|s| s.heure_debut.clone())
            .or(m.time.clone())
            .unwrap_or_default(),
        heure_fin: sheet.and_then(|s| s.heure_fin.clone()).unwrap_or_default(),
        temps_match: sheet
            .and_then(|s| s.temps_match.clone())
            .or(m.duration.clone())
            .unwrap_or_default(),
        lieu: sheet
            .and_then(|s| s.lieu.clone())
            .or(m.location.clone())
            .unwrap_or_default(),
        nom_resp_a: sheet
            .and_then(|s| s.nom_responsable_a.clone())
            .unwrap_or_default(),
        nom_resp_b: sheet
            .and_then(|s| s.nom_responsable_b.clone())
            .unwrap_or_default(),
        score_a: sheet
            .and_then(|s| s.score_a)
            .or(m.team1_score)
            .map(|v| v.to_string())
            .unwrap_or_default(),
        score_b: sheet
            .and_then(|s| s.score_b)
            .or(m.team2_score)
            .map(|v| v.to_string())
            .unwrap_or_default(),
        plaque: sheet.and_then(|s| s.plaque.clone()).unwrap_or_default(),
        exempts_a: sheet
            .and_then(|s| s.exempts_a)
            .map(|v| v.to_string())
            .unwrap_or_default(),
        exempts_b: sheet
            .and_then(|s| s.exempts_b)
            .map(|v| v.to_string())
            .unwrap_or_default(),
        remarques: sheet.and_then(|s| s.remarques.clone()).unwrap_or_default(),
        joueurs_a: normalize_players(&sheet.map(|s| s.joueurs_a.clone()).unwrap_or_default()),
        joueurs_b: normalize_players(&sheet.map(|s| s.joueurs_b.clone()).unwrap_or_default()),
    }
}

/// Construit la requête `UpsertMatchSheetRequest` depuis les valeurs du
/// formulaire : texte vide (ou espaces) → `None` (via `empty_to_none`, qui
/// trim), nombres invalides → `None` (parse sans trim, comportement
/// historique), signatures toujours `None`.
#[must_use]
pub fn build_upsert_request(
    form: &SheetFormValues,
    date: OffsetDateTime,
    club_a_id: Uuid,
    club_b_id: Uuid,
) -> UpsertMatchSheetRequest {
    UpsertMatchSheetRequest {
        championnat: empty_to_none(&form.championnat),
        division: empty_to_none(&form.division),
        date,
        journee: form.journee.parse::<i32>().ok(),
        heure_debut: empty_to_none(&form.heure_debut),
        heure_fin: empty_to_none(&form.heure_fin),
        temps_match: empty_to_none(&form.temps_match),
        lieu: empty_to_none(&form.lieu),
        club_a_id,
        club_b_id,
        nom_responsable_a: empty_to_none(&form.nom_resp_a),
        nom_responsable_b: empty_to_none(&form.nom_resp_b),
        joueurs_a: form.joueurs_a.clone(),
        joueurs_b: form.joueurs_b.clone(),
        score_a: form.score_a.parse::<i32>().ok(),
        score_b: form.score_b.parse::<i32>().ok(),
        plaque: empty_to_none(&form.plaque),
        exempts_a: form.exempts_a.parse::<i32>().ok(),
        exempts_b: form.exempts_b.parse::<i32>().ok(),
        remarques: empty_to_none(&form.remarques),
        signature_a: None,
        signature_b: None,
    }
}

#[cfg(test)]
mod tests;
