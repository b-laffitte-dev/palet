//! Composants de l'espace super admin (`/admin`) : un panel CRUD par objet
//! métier (utilisateurs, clubs, fédérations, divisions, joueurs, équipes,
//! compétitions, championnats, matchs, actualités).
//!
//! Chaque panel charge sa liste via `ApiService::admin_*`, affiche une table
//! avec actions (modifier / supprimer) et un formulaire de création/édition.

pub mod champions_panel;
pub mod clubs_panel;
pub mod competitions_panel;
pub mod divisions_panel;
pub mod federations_panel;
pub mod matchs_panel;
pub mod news_panel;
pub mod players_panel;
pub mod teams_panel;
pub mod users_panel;

use dioxus::prelude::*;
use uuid::Uuid;

/// Champ de formulaire étiqueté (label + contrôle enfant).
#[component]
pub fn Field(label: String, children: Element) -> Element {
    rsx! {
        label { class: "block",
            span { class: "block text-sm mb-1 text-brand-green-200", "{label}" }
            {children}
        }
    }
}

/// `""` (ou espaces) -> `None` : champs optionnels des formulaires admin.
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

/// Vrai si `id` est l'identifiant de l'utilisateur connecté (badge « vous »).
#[must_use]
pub fn is_self_id(self_id: Option<Uuid>, id: Uuid) -> bool {
    self_id == Some(id)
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
mod tests {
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
}
