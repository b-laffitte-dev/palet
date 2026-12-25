//! Helpers des formulaires : champs optionnels, UUID saisis, conversion
//! `datetime-local` et confirmation de suppression.
//!
//! Utilisés par les panels admin (`components/admin/*_panel.rs`) et la
//! feuille de match (`pages/match_sheet.rs`). Pure Rust sauf
//! `confirm_delete` (`window.confirm` en WASM, `false` hors navigateur).

/// `""` (ou espaces) -> `None` : champs optionnels des formulaires.
#[must_use]
pub fn empty_to_none(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

/// Parse un UUID saisi dans un formulaire ; `""` -> `None`.
#[must_use]
pub fn parse_uuid_opt(s: &str) -> Option<uuid::Uuid> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        uuid::Uuid::parse_str(t).ok()
    }
}

/// Convertit une valeur d'input `datetime-local` (`2026-12-01T10:00`) en
/// RFC 3339 (`2026-12-01T10:00:00Z`) attendue par l'API.
#[must_use]
pub fn datetime_local_to_rfc3339(s: &str) -> String {
    let t = s.trim();
    if t.len() == 16 {
        format!("{t}:00Z")
    } else if t.ends_with('Z') || t.contains('+') {
        t.to_string()
    } else if t.len() == 19 {
        format!("{t}Z")
    } else {
        t.to_string()
    }
}

/// Demande confirmation avant une suppression (`window.confirm` en WASM).
pub fn confirm_delete(what: &str, name: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| {
                w.confirm_with_message(&format!(
                    "Supprimer {what} « {name} » ? Cette action est définitive."
                ))
                .ok()
            })
            .unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (what, name);
        false
    }
}

#[cfg(test)]
mod tests;
