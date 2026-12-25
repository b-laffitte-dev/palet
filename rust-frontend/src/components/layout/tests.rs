//! Tests unitaires de [`read_list`] (layout/mod.rs) : fonction pure, testée
//! sans runtime Dioxus. L'abonnement au signal reste assuré par l'appelant
//! (`resource.read()` évalué au site d'appel, comme le code inline
//! historique) — voir le commentaire de doc de `read_list`.

use super::*;

#[test]
fn read_list_retourne_les_elements_charges() {
    let state: Option<Result<Vec<String>, String>> =
        Some(Ok(vec!["a".to_string(), "b".to_string(), "c".to_string()]));
    assert_eq!(
        read_list(&state),
        vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
}

#[test]
fn read_list_vide_pendant_le_chargement() {
    let state: Option<Result<Vec<String>, String>> = None;
    assert!(read_list(&state).is_empty());
}

#[test]
fn read_list_vide_en_erreur() {
    let state: Option<Result<Vec<String>, String>> = Some(Err("boom".to_string()));
    assert!(read_list(&state).is_empty());
}

#[test]
fn read_list_renvoie_une_copie_des_elements() {
    let original = vec![1, 2, 3];
    let state: Option<Result<Vec<i32>, String>> = Some(Ok(original.clone()));
    let copie = read_list(&state);
    assert_eq!(copie, vec![1, 2, 3]);
    // La liste renvoyée est bien un clone, pas une référence à l'original.
    let mut original_modifie = original.clone();
    original_modifie.push(4);
    assert_eq!(copie, vec![1, 2, 3]);
    assert_eq!(original_modifie, vec![1, 2, 3, 4]);
}
