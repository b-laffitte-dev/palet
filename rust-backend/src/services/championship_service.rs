//! Championship Service - Business logic for championships
//!
//! Validation métier de création de championnat, partagée par les handlers
//! (`championship_handler` et `superadmin_handler`).

use palet_shared::CreateChampionshipRequest;

use crate::db::{Database, DatabaseError};

/// Validation métier d'une création de championnat (issue #49) : organisateur
/// existant (404), ligue existante (404) et unicité `(league_id, season, name)`
/// (409). Les champs texte, `divisions` et `total_journees` sont validés par
/// `CreateChampionshipRequest::validated`.
pub async fn validate_create_championship(
    db: &Database,
    req: &CreateChampionshipRequest,
) -> Result<(), DatabaseError> {
    match db.users.find_by_id(req.organizer_id).await? {
        Some(_) => {}
        None => {
            return Err(DatabaseError::NotFound(
                "Organisateur introuvable".to_string(),
            ))
        }
    }
    match db.leagues.get_league(req.league_id).await? {
        Some(_) => {}
        None => {
            return Err(DatabaseError::NotFound(format!(
                "Ligue {} introuvable",
                req.league_id
            )))
        }
    }
    let existing = db
        .championships
        .get_championships_by_league(req.league_id)
        .await?;
    if existing
        .iter()
        .any(|c| c.season == req.season && c.name == req.name)
    {
        return Err(DatabaseError::Conflict(format!(
            "Un championnat « {} » existe déjà pour cette ligue en {}",
            req.name, req.season
        )));
    }
    Ok(())
}
