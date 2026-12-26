//! Types division (D1, D2…) et requêtes de création / mise à jour.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// A departmental division (D1, D2, D3…) of a league.
///
/// Divisions are dynamic: the federal space (`/federation`) can create as
/// many as needed for a league and season, and the home page renders one tab
/// per division. Since migration 0018, a division belongs to a league
/// (`league_id` → `leagues`), itself attached to a federation.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Division {
    pub id: Uuid,
    /// Short label shown on the tab, e.g. "D1"
    pub name: String,
    /// Ligue de rattachement (colonne `league_id` → `leagues`).
    pub league_id: Uuid,
    /// Season, e.g. "2026-2027"
    pub season: String,
    /// Display order of the tab (1 = first)
    pub position: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Normalise un nom de division (trim + majuscules) et vérifie le format
/// commun à la création et à la mise à jour : 12 caractères max,
/// alphanumérique ASCII, avec le message d'erreur partagé.
///
/// Le cas « vide après trim » est laissé aux appelants : le message d'erreur
/// diffère entre création (« est requis ») et mise à jour (message de format).
fn normalize_division_name(raw: &str) -> Result<String, String> {
    let upper = raw.trim().to_uppercase();
    if upper.len() > 12 || !upper.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(
            "Le nom de la division doit être alphanumérique (12 caractères max)".to_string(),
        );
    }
    Ok(upper)
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateDivisionRequest {
    pub name: String,
    /// Ligue de rattachement (doit désigner une ligue existante).
    pub league_id: Uuid,
    pub season: String,
}

impl CreateDivisionRequest {
    /// Normalize (trim, uppercase name) and validate the request.
    ///
    /// Returns the normalized `(name, season)` or an error message
    /// suitable for a 400 response. `league_id` est un Uuid : sa validité
    /// référentielle est contrôlée par le handler (ligue existante).
    pub fn validated(&self) -> Result<(String, String), String> {
        let name = normalize_division_name(&self.name)?;
        if name.is_empty() {
            return Err("Le nom de la division est requis (ex. D4)".to_string());
        }
        let season = self.season.trim().to_string();
        if season.is_empty() {
            return Err("La saison est requise (ex. 2026-2027)".to_string());
        }
        Ok((name, season))
    }
}

/// Mise à jour partielle d'une division (super admin). Le nom, s'il est
/// fourni, est normalisé en majuscules alphanumériques (comme à la création).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateDivisionRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub league_id: Option<Uuid>,
    #[serde(default)]
    pub season: Option<String>,
}

/// Champs normalisés d'une mise à jour de division :
/// `(name, league_id, season)`.
pub type ValidatedDivisionUpdate = (Option<String>, Option<Uuid>, Option<String>);

impl UpdateDivisionRequest {
    /// Retourne `(name, league_id, season)` normalisés (les `Some` uniquement).
    pub fn validated(&self) -> Result<ValidatedDivisionUpdate, String> {
        let name = match &self.name {
            Some(n) => {
                let upper = normalize_division_name(n)?;
                if upper.is_empty() {
                    // Comme à l'original : un nom vide est signalé avec le
                    // message de format, pas celui de « requis ».
                    return Err(
                        "Le nom de la division doit être alphanumérique (12 caractères max)"
                            .to_string(),
                    );
                }
                Some(upper)
            }
            None => None,
        };
        let season = self.season.as_ref().map(|s| s.trim().to_string());
        if let Some(s) = &season {
            if s.is_empty() {
                return Err("La saison ne peut pas être vide".to_string());
            }
        }
        Ok((name, self.league_id, season))
    }
}
