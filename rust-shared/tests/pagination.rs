//! Tests de pagination (issue #42).
//!
//! Déplacés depuis le module inline `#[cfg(test)]` de `src/lib.rs` : ils ne
//! testent que l'API publique de `palet_shared`.

use palet_shared::{paginate_slice, PaginationParams};

/// Issue #42 : paramètres de pagination validés (page >= 1, 1 <= limit <= 100).
#[test]
fn pagination_params_valides_et_bornes() {
    // défauts
    assert_eq!(PaginationParams::default().validated().unwrap(), (1, 20));
    // valides
    assert_eq!(
        PaginationParams {
            page: Some(3),
            limit: Some(100)
        }
        .validated()
        .unwrap(),
        (3, 100)
    );
    // invalides -> Err (400 côté handler)
    for (p, l) in [
        (Some(0), None),
        (Some(-5), None),
        (None, Some(0)),
        (None, Some(101)),
        (None, Some(-1)),
    ] {
        assert!(
            PaginationParams { page: p, limit: l }.validated().is_err(),
            "accepté à tort : page={p:?} limit={l:?}"
        );
    }
}

#[test]
fn pagination_compute_et_paginate_slice_reelles() {
    let items: Vec<i32> = (1..=45).collect();
    let (page1, meta1) = paginate_slice(&items, 1, 20);
    assert_eq!(page1.len(), 20);
    assert_eq!(meta1.total_items, 45);
    assert_eq!(meta1.total, 3);
    assert!(meta1.has_next && !meta1.has_previous);

    let (page3, meta3) = paginate_slice(&items, 3, 20);
    assert_eq!(page3, vec![41, 42, 43, 44, 45]);
    assert!(!meta3.has_next && meta3.has_previous);

    // page hors bornes -> liste vide, has_next false
    let (vide, meta_vide) = paginate_slice(&items, 99, 20);
    assert!(vide.is_empty());
    assert!(!meta_vide.has_next);

    // liste vide
    let (rien, meta_rien) = paginate_slice::<i32>(&[], 1, 20);
    assert!(rien.is_empty());
    assert_eq!(meta_rien.total, 0);
    assert_eq!(meta_rien.total_items, 0);
}
