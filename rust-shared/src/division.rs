//! Types division (D1, D2…) et requêtes de création / mise à jour.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{Identifiable, Timestamped};

/// A departmental division (D1, D2, D3…) of a league (département).
///
/// Divisions are dynamic: the federal space (`/federation`) can create as
/// many as needed for a league and season, and the home page renders one tab
/// per division.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Division {
    pub id: Uuid,
    /// Short label shown on the tab, e.g. "D1"
    pub name: String,
    /// Department league, e.g. "Deux-Sèvres"
    pub league: String,
    /// Season, e.g. "2026-2027"
    pub season: String,
    /// Display order of the tab (1 = first)
    pub position: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl Identifiable for Division {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Timestamped for Division {
    fn created_at(&self) -> &OffsetDateTime {
        &self.created_at
    }
    fn updated_at(&self) -> &OffsetDateTime {
        &self.updated_at
    }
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
    pub league: String,
    pub season: String,
}

impl CreateDivisionRequest {
    /// Normalize (trim, uppercase name) and validate the request.
    ///
    /// Returns the normalized `(name, league, season)` or an error message
    /// suitable for a 400 response.
    pub fn validated(&self) -> Result<(String, String, String), String> {
        let name = normalize_division_name(&self.name)?;
        if name.is_empty() {
            return Err("Le nom de la division est requis (ex. D4)".to_string());
        }
        let league = self.league.trim().to_string();
        if league.is_empty() {
            return Err("La ligue (département) est requise".to_string());
        }
        let season = self.season.trim().to_string();
        if season.is_empty() {
            return Err("La saison est requise (ex. 2026-2027)".to_string());
        }
        Ok((name, league, season))
    }
}

/// Mise à jour partielle d'une division (super admin). Le nom, s'il est
/// fourni, est normalisé en majuscules alphanumériques (comme à la création).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateDivisionRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub league: Option<String>,
    #[serde(default)]
    pub season: Option<String>,
}

/// Champs normalisés d'une mise à jour de division : `(name, league, season)`.
pub type ValidatedDivisionUpdate = (Option<String>, Option<String>, Option<String>);

impl UpdateDivisionRequest {
    /// Retourne `(name, league, season)` normalisés (les `Some` uniquement).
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
        let league = self.league.as_ref().map(|l| l.trim().to_string());
        if let Some(l) = &league {
            if l.is_empty() {
                return Err("La ligue (département) ne peut pas être vide".to_string());
            }
        }
        let season = self.season.as_ref().map(|s| s.trim().to_string());
        if let Some(s) = &season {
            if s.is_empty() {
                return Err("La saison ne peut pas être vide".to_string());
            }
        }
        Ok((name, league, season))
    }
}
