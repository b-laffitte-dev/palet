//! Composants de structure de page partagés par les pages de `pages/`.
//!
//! Ces composants factorisent les wrappers et états réellement dupliqués
//! dans les pages sans changer le HTML rendu ni les classes :
//!
//! - [`PageShell`] : `Layout` + `main` + conteneur centré, avec titre
//!   (`h1.page-title`) et sous-titre (`p.page-sub`) optionnels ;
//! - [`Loading`] : état « Chargement… » (`p.page-empty`) ;
//! - [`ErrorState`] : erreur de resource (`p.page-error`, préfixe
//!   « Erreur » par défaut) ;
//! - [`EmptyState`] : liste vide (`p.page-empty` + message) ;
//! - [`AccessDenied`] : page « accès refusé » des espaces protégés.
//!
//! [`PageShell`] et [`AccessDenied`] rendent [`Layout`], qui dépend du
//! contexte routeur/auth : ils ne sont pas testables en SSR isolément
//! (seuls [`Loading`], [`ErrorState`] et [`EmptyState`] le sont, voir
//! `page_shell/tests.rs`).

use super::Layout;
use dioxus::prelude::*;

/// Wrapper de page standard : `Layout` + `main.flex-1.px-4.py-6.lg:px-8.lg:py-8`
/// + conteneur centré, avec titre et sous-titre optionnels.
///
/// - `title` / `subtitle` vides (défaut) : pas de `h1` / `p.page-sub` rendu ;
/// - `container_class` : classe du conteneur interne (« max-w-7xl mx-auto »
///   par défaut, « max-w-3xl mx-auto » ou « max-w-5xl mx-auto » selon les
///   pages, ou les conteneurs `blog-container` du blog).
#[component]
pub fn PageShell(
    #[props(default)] title: String,
    #[props(default)] subtitle: String,
    #[props(default = "max-w-7xl mx-auto".to_string())] container_class: String,
    children: Element,
) -> Element {
    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "{container_class}",
                    if !title.is_empty() {
                        h1 { class: "page-title", "{title}" }
                    }
                    if !subtitle.is_empty() {
                        p { class: "page-sub", "{subtitle}" }
                    }
                    {children}
                }
            }
        }
    }
}

/// État « Chargement… » standard d'une resource de page.
#[component]
pub fn Loading() -> Element {
    rsx! {
        p { class: "page-empty", "Chargement…" }
    }
}

/// Erreur de resource d'une page : `p.page-error` avec le message
/// « {prefix} : {error} » (« Erreur » par défaut, ex. « Match introuvable »,
/// « Erreur équipes »).
#[component]
pub fn ErrorState(
    error: String,
    #[props(default = "Erreur".to_string())] prefix: String,
) -> Element {
    let message = format!("{prefix} : {error}");
    rsx! {
        p { class: "page-error", "{message}" }
    }
}

/// État « liste vide » d'une page : `p.page-empty` + message dédié.
#[component]
pub fn EmptyState(message: String) -> Element {
    rsx! {
        p { class: "page-empty", "{message}" }
    }
}

/// Page « accès refusé » standard des espaces protégés (administration,
/// mon club, arbitrage) : titre + message selon que le visiteur est anonyme
/// (message dédié + lien de connexion) ou connecté avec un rôle insuffisant.
#[component]
pub fn AccessDenied(
    title: String,
    anonymous: bool,
    anonymous_message: String,
    restricted_message: String,
) -> Element {
    rsx! {
        PageShell { title: title,
            if anonymous {
                p { class: "page-sub", "{anonymous_message}" }
                Link { to: "/connexion", class: "badge", "Se connecter" }
            } else {
                p { class: "page-sub", "{restricted_message}" }
            }
        }
    }
}

#[cfg(test)]
mod tests;
