//! Composants de l'espace super admin (`/admin`) : un panel CRUD par objet
//! métier (utilisateurs, clubs, fédérations, divisions, joueurs, équipes,
//! compétitions, championnats, matchs, actualités).
//!
//! Chaque panel charge sa liste via `ApiService::admin_*`, affiche une table
//! avec actions (modifier / supprimer) et un formulaire de création/édition.
//!
//! Les helpers de formulaires (`empty_to_none`, `parse_uuid_opt`,
//! `datetime_local_to_rfc3339`, `confirm_delete`) vivent dans
//! [`crate::utils::forms`].

pub mod champions_panel;
pub mod clubs_panel;
pub mod competitions_panel;
pub mod divisions_panel;
pub mod federations_panel;
pub mod leagues_panel;
pub mod matchs_panel;
pub mod news_panel;
pub mod panel_helpers;
pub mod players_panel;
pub mod teams_panel;
pub mod users_panel;

pub use panel_helpers::{spawn_action, Feedback, RowActions};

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

/// Vrai si `id` est l'identifiant de l'utilisateur connecté (badge « vous »).
#[must_use]
pub fn is_self_id(self_id: Option<Uuid>, id: Uuid) -> bool {
    self_id == Some(id)
}
