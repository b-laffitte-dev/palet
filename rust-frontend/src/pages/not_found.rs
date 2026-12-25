//! Page 404

use crate::components::layout::PageShell;
use dioxus::prelude::*;

/// Page component
#[component]
pub fn NotFound() -> Element {
    rsx! {
        PageShell {
            title: "404".to_string(),
            subtitle: "Cette page n'existe pas.".to_string(),
            Link { to: "/", class: "badge", "Retour à l'accueil" }
        }
    }
}
