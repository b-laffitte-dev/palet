//! Layout components for Palet Vendéen Frontend

pub mod app_layout;
pub mod footer;
pub mod header;
pub mod mobile_nav;
pub mod page_shell;
pub mod sticky_header;

pub use app_layout::Layout;
pub use footer::Footer;
pub use header::Header;
pub use mobile_nav::MobileNav;
pub use page_shell::{AccessDenied, EmptyState, ErrorState, Loading, PageShell};
pub use sticky_header::StickyHeader;

/// Lecteur d'état d'une resource de liste : renvoie les éléments chargés,
/// ou une liste vide pendant le chargement (`None`) ou en erreur (`Err`).
///
/// Partagée par les panels admin et les pages. Fonction **pure** : l'appelant
/// passe `&resource.read()`, c'est-à-dire qu'il effectue la lecture au même
/// endroit que le code inline historique (`match &*resource.read() { .. }`).
/// L'abonnement Dioxus est donc structurellement identique : `read()` est
/// évalué dans la portée réactive du composant, pendant son rendu.
///
/// Ce choix de signature (état lu plutôt que `&Resource`) rend la fonction
/// testable unitairement sans runtime ni async.
#[must_use]
pub fn read_list<T: Clone>(state: &Option<Result<Vec<T>, String>>) -> Vec<T> {
    match state {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
