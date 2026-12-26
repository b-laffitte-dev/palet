//! Types ligue et requêtes de création / mise à jour.
//!
//! Une ligue (départementale, ex. « Deux-Sèvres ») est rattachée à une
//! fédération (`federation_id`, NULL possible comme `clubs.federation_id`)
//! et porte les divisions (`divisions.league_id`), les clubs
//! (`clubs.league_id`) et les championnats (`championships.league_id`).
//! Hiérarchie : Fédération → Ligue → Division.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct League {
    pub id: Uuid,
    pub name: String,
    /// Fédération de rattachement (colonne `federation_id`, NULL possible).
    #[serde(default)]
    pub federation_id: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Création d'une ligue (super admin). Le nom est normalisé (trim) et la
/// fédération de rattachement est requise.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateLeagueRequest {
    pub name: String,
    pub federation_id: Uuid,
}

impl CreateLeagueRequest {
    /// Retourne le nom normalisé ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<String, String> {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            return Err("Le nom de la ligue est requis".to_string());
        }
        Ok(name)
    }
}

/// Mise à jour partielle d'une ligue (super admin).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UpdateLeagueRequest {
    #[serde(default)]
    pub name: Option<String>,
    /// `Some(Some(id))` = rattacher à cette fédération, `Some(None)` =
    /// détacher (NULL), `None` = laisser inchangé.
    #[serde(default, with = "crate::double_option")]
    pub federation_id: Option<Option<Uuid>>,
}

impl UpdateLeagueRequest {
    /// Retourne le nom normalisé s'il est fourni, ou un message d'erreur.
    pub fn validated(&self) -> Result<Option<String>, String> {
        match &self.name {
            Some(n) => {
                let name = n.trim().to_string();
                if name.is_empty() {
                    return Err("Le nom de la ligue ne peut pas être vide".to_string());
                }
                Ok(Some(name))
            }
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_league_normalise_le_nom() {
        let req = CreateLeagueRequest {
            name: "  Deux-Sèvres  ".to_string(),
            federation_id: Uuid::new_v4(),
        };
        assert_eq!(req.validated().expect("valide"), "Deux-Sèvres");
    }

    #[test]
    fn create_league_rejette_un_nom_vide() {
        let req = CreateLeagueRequest {
            name: "   ".to_string(),
            federation_id: Uuid::new_v4(),
        };
        assert!(req.validated().is_err());
    }

    #[test]
    fn update_league_accepte_un_nom_partiel() {
        let req = UpdateLeagueRequest {
            name: Some(" Vendée ".to_string()),
            federation_id: None,
        };
        assert_eq!(req.validated().expect("valide"), Some("Vendée".to_string()));
        let sans_nom = UpdateLeagueRequest::default();
        assert_eq!(sans_nom.validated().expect("valide"), None);
    }

    #[test]
    fn update_league_rejette_un_nom_vide() {
        let req = UpdateLeagueRequest {
            name: Some("  ".to_string()),
            federation_id: None,
        };
        assert!(req.validated().is_err());
    }

    #[test]
    fn update_league_distingue_absent_null_et_valeur_pour_federation_id() {
        // absent -> None (inchangé)
        let req: UpdateLeagueRequest = serde_json::from_str(r#"{"name":"D1"}"#).expect("absent");
        assert_eq!(req.federation_id, None);
        // null -> Some(None) (détaché)
        let req: UpdateLeagueRequest =
            serde_json::from_str(r#"{"federation_id":null}"#).expect("null");
        assert_eq!(req.federation_id, Some(None));
        // uuid -> Some(Some(id))
        let id = Uuid::new_v4();
        let req: UpdateLeagueRequest =
            serde_json::from_value(serde_json::json!({"federation_id": id})).expect("valeur");
        assert_eq!(req.federation_id, Some(Some(id)));
    }

    #[test]
    fn league_json_round_trip() {
        let league = League {
            id: Uuid::new_v4(),
            name: "Deux-Sèvres".to_string(),
            federation_id: Some(Uuid::new_v4()),
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };
        let json = serde_json::to_string(&league).expect("serialize");
        let back: League = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, league);
    }
}
