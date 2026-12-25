//! Types fédération et requêtes de création / mise à jour.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::Identifiable;
use crate::news::slugify;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Federation {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl Identifiable for Federation {
    fn id(&self) -> &Uuid {
        &self.id
    }
}

/// Création d'une fédération (super admin). Le slug est normalisé via
/// [`slugify`] ; s'il est vide, il est dérivé du nom.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateFederationRequest {
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub description: Option<String>,
}

impl CreateFederationRequest {
    /// Retourne `(name, slug)` normalisés ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<(String, String), String> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("Le nom de la fédération est requis".to_string());
        }
        let source = if self.slug.trim().is_empty() {
            &self.name
        } else {
            &self.slug
        };
        let slug = slugify(source);
        if slug.is_empty() {
            return Err("Le slug de la fédération est invalide".to_string());
        }
        Ok((name, slug))
    }
}

/// Mise à jour partielle d'une fédération (super admin).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateFederationRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

impl UpdateFederationRequest {
    /// Retourne le slug normalisé s'il est fourni, ou un message d'erreur.
    pub fn validated(&self) -> Result<Option<String>, String> {
        match &self.slug {
            Some(s) => {
                let slug = slugify(s);
                if slug.is_empty() {
                    return Err("Le slug de la fédération est invalide".to_string());
                }
                Ok(Some(slug))
            }
            None => Ok(None),
        }
    }
}
