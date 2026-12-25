use super::*;

#[test]
fn empty_to_none_trimme_et_distingue_vide() {
    assert_eq!(empty_to_none(""), None);
    assert_eq!(empty_to_none("   "), None);
    assert_eq!(empty_to_none(" D1 "), Some("D1".to_string()));
}

#[test]
fn parse_uuid_opt_accepte_un_uuid_et_rejette_le_vide() {
    assert_eq!(parse_uuid_opt(""), None);
    assert_eq!(parse_uuid_opt("  "), None);
    assert_eq!(parse_uuid_opt("not-a-uuid"), None);
    let id = uuid::Uuid::new_v4();
    assert_eq!(parse_uuid_opt(&id.to_string()), Some(id));
}

#[test]
fn datetime_local_to_rfc3339_complete_les_formats_partiels() {
    assert_eq!(
        datetime_local_to_rfc3339("2026-12-01T10:00"),
        "2026-12-01T10:00:00Z"
    );
    assert_eq!(
        datetime_local_to_rfc3339("2026-12-01T10:00:30"),
        "2026-12-01T10:00:30Z"
    );
    assert_eq!(
        datetime_local_to_rfc3339("2026-12-01T10:00:30Z"),
        "2026-12-01T10:00:30Z"
    );
}

/// Hors WASM (tests natifs), pas de `window.confirm` : `false` sans panic.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn confirm_delete_hors_wasm_renvoie_false_sans_panic() {
    assert!(!confirm_delete("le club", "Luçon Palet Club"));
}
