//! Helpers de résolution des noms de ligues.
//!
//! Depuis la migration 0018 (hiérarchie Fédération → Ligue → Division),
//! les divisions, clubs et championnats ne portent que `league_id` : le
//! frontend résout le nom affiché via le référentiel `GET /leagues`.

use palet_shared::League;
use std::collections::HashMap;
use uuid::Uuid;

/// Index `league_id → nom` construit depuis la liste des ligues.
#[must_use]
pub fn league_name_map(leagues: &[League]) -> HashMap<Uuid, String> {
    leagues.iter().map(|l| (l.id, l.name.clone())).collect()
}

/// Nom de la ligue désignée par `id`, ou chaîne vide si inconnue.
#[must_use]
pub fn league_name<'a>(map: &'a HashMap<Uuid, String>, id: &Uuid) -> &'a str {
    map.get(id).map(String::as_str).unwrap_or("")
}
