//! Tests de caractérisation des helpers `Option<Option<T>>`.
//!
//! Ils figent le comportement actuel — champ absent = `None` (inchangé),
//! `null` = `Some(None)` (effacer), valeur = `Some(Some(v))` — pour les
//! DEUX chemins d'attribut serde publics, avant/après la fusion de
//! `double_option::deserialize` et `de_option_option` en une implémentation
//! unique (le second étant désormais un wrapper mince du premier).

use palet_shared::{UpdateClubRequest, UpdateTeamRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// DTO de test utilisant le chemin `with = "palet_shared::double_option"`
/// (même forme que `UpdateTeamRequest.division_id` dans le crate).
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct ViaDoubleOption {
    #[serde(default, with = "palet_shared::double_option")]
    field: Option<Option<String>>,
}

/// DTO de test utilisant le chemin
/// `deserialize_with = "palet_shared::de_option_option"` (même forme que
/// `AdminUpdateUserRequest.club_id` dans le crate).
#[derive(Debug, Deserialize, PartialEq)]
struct ViaDeOptionOption {
    #[serde(default, deserialize_with = "palet_shared::de_option_option")]
    field: Option<Option<String>>,
}

#[test]
fn double_option_distingue_absent_null_et_valeur() {
    let absent: ViaDoubleOption = serde_json::from_str(r#"{}"#).unwrap();
    assert_eq!(absent.field, None);

    let nul: ViaDoubleOption = serde_json::from_str(r#"{"field":null}"#).unwrap();
    assert_eq!(nul.field, Some(None));

    let valeur: ViaDoubleOption = serde_json::from_str(r#"{"field":"x"}"#).unwrap();
    assert_eq!(valeur.field, Some(Some("x".to_string())));
}

#[test]
fn de_option_option_distingue_absent_null_et_valeur() {
    let absent: ViaDeOptionOption = serde_json::from_str(r#"{}"#).unwrap();
    assert_eq!(absent.field, None);

    let nul: ViaDeOptionOption = serde_json::from_str(r#"{"field":null}"#).unwrap();
    assert_eq!(nul.field, Some(None));

    let valeur: ViaDeOptionOption = serde_json::from_str(r#"{"field":"x"}"#).unwrap();
    assert_eq!(valeur.field, Some(Some("x".to_string())));
}

#[test]
fn les_deux_chemins_option_option_sont_equivalents() {
    for json in [r#"{}"#, r#"{"field":null}"#, r#"{"field":"x"}"#] {
        let a: ViaDoubleOption = serde_json::from_str(json).unwrap();
        let b: ViaDeOptionOption = serde_json::from_str(json).unwrap();
        assert_eq!(
            a.field, b.field,
            "divergence entre les deux chemins pour {json}"
        );
    }
}

#[test]
fn double_option_serialize_comportement_actuel_fige() {
    // Some(Some(v)) -> valeur JSON -> Some(Some(v)) : round-trip stable.
    let original = ViaDoubleOption {
        field: Some(Some("x".to_string())),
    };
    let json = serde_json::to_string(&original).unwrap();
    assert_eq!(json, r#"{"field":"x"}"#);
    let back: ViaDoubleOption = serde_json::from_str(&json).unwrap();
    assert_eq!(back, original);

    // Comportement actuel : `None` et `Some(None)` se sérialisent tous deux
    // en `null`, et `null` se désérialise en `Some(None)` (pas en `None`).
    let none = ViaDoubleOption { field: None };
    assert_eq!(serde_json::to_string(&none).unwrap(), r#"{"field":null}"#);
    let some_none = ViaDoubleOption { field: Some(None) };
    assert_eq!(
        serde_json::to_string(&some_none).unwrap(),
        r#"{"field":null}"#
    );
    let relu: ViaDoubleOption = serde_json::from_str(r#"{"field":null}"#).unwrap();
    assert_eq!(relu.field, Some(None));
}

#[test]
fn update_team_request_division_id_distingue_absent_null_et_valeur() {
    // Chemin réel du crate : `#[serde(default, with = "crate::double_option")]`.
    let absent: UpdateTeamRequest = serde_json::from_str(r#"{}"#).unwrap();
    assert_eq!(absent.division_id, None);

    let nul: UpdateTeamRequest = serde_json::from_str(r#"{"division_id":null}"#).unwrap();
    assert_eq!(nul.division_id, Some(None));

    let valeur: UpdateTeamRequest =
        serde_json::from_str(r#"{"division_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb"}"#).unwrap();
    assert_eq!(
        valeur.division_id,
        Some(Some(
            Uuid::parse_str("e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb").unwrap()
        ))
    );
}

#[test]
fn update_club_request_federation_id_distingue_absent_null_et_valeur() {
    // Chemin réel du crate : `#[serde(default, with = "crate::double_option")]`.
    let absent: UpdateClubRequest = serde_json::from_str(r#"{}"#).unwrap();
    assert_eq!(absent.federation_id, None);

    let nul: UpdateClubRequest = serde_json::from_str(r#"{"federation_id":null}"#).unwrap();
    assert_eq!(nul.federation_id, Some(None));

    let valeur: UpdateClubRequest =
        serde_json::from_str(r#"{"federation_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb"}"#)
            .unwrap();
    assert_eq!(
        valeur.federation_id,
        Some(Some(
            Uuid::parse_str("e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb").unwrap()
        ))
    );
}
