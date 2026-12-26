//! League Service - vérifications métier partagées sur les ligues.

use uuid::Uuid;

use crate::db::{Database, DatabaseError};

/// Vérifie que la ligue désigne une ligue existante (404 sinon).
///
/// Utilisé par les handlers qui reçoivent un `league_id` (création/mise à
/// jour de division, club, championnat) — miroir du contrôle d'existence de
/// la fédération (issue #44).
pub async fn ensure_league_exists(db: &Database, league_id: Uuid) -> Result<(), DatabaseError> {
    match db.leagues.get_league(league_id).await? {
        Some(_) => Ok(()),
        None => Err(DatabaseError::NotFound(format!(
            "Ligue {league_id} introuvable"
        ))),
    }
}
