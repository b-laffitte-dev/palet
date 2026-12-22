//! Page liste des clubs — GET /clubs, recherche côté client
//!
//! Tout compte connecté voit la liste complète ; hors rôle fédération+, seule
//! la fiche de son propre club est accessible (les autres cartes ne sont pas
//! des liens — le garde de route redirigerait vers `/clubs` de toute façon).

use crate::components::layout::Layout;
use crate::hooks::use_auth::{use_auth, AuthState};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{Club, UserRole};
use uuid::Uuid;

/// Hors rôle fédération+, seul le détail de son propre club est accessible.
fn peut_voir_fiche_club(auth: &AuthState, club_id: Uuid) -> bool {
    auth.user
        .as_ref()
        .map(|u| u.role.at_least(UserRole::Federation) || u.club_id == Some(club_id))
        .unwrap_or(false)
}

/// Carte club : lien vers la fiche détail si l'utilisateur y a accès,
/// simple carte sinon.
#[component]
fn ClubCard(club: Club, avec_lien: bool) -> Element {
    let divisions_label = if club.divisions.is_empty() {
        "Aucune division".to_string()
    } else {
        club.divisions
            .iter()
            .map(|d| d.name.clone())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let contenu = rsx! {
        h3 { "{club.name}" }
        p { class: "muted", "{club.code} — {club.city} ({club.league})" }
        p { class: "muted", "Divisions : {divisions_label}" }
        p { class: "muted", "{club.players_count} joueurs · {club.teams_count} équipes" }
    };
    if avec_lien {
        rsx! {
            Link { to: "/clubs/{club.id}", key: "{club.id}", class: "page-card",
                {contenu}
            }
        }
    } else {
        rsx! {
            div { key: "{club.id}", class: "page-card",
                {contenu}
            }
        }
    }
}

#[component]
pub fn Clubs() -> Element {
    let api = ApiService::new();
    let auth = use_auth();
    let mut q = use_signal(String::new);
    let clubs = use_resource(move || {
        let api = api.clone();
        async move { api.get_clubs().await }
    });

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "max-w-7xl mx-auto",
                    h1 { class: "page-title", "Clubs" }
                    p { class: "page-sub", "Les clubs affiliés du palet en Deux-Sèvres." }
                    div { class: "page-filters",
                        input {
                            class: "page-input",
                            r#type: "search",
                            placeholder: "Rechercher un club, une ville…",
                            value: "{q}",
                            oninput: move |evt: FormEvent| q.set(evt.value()),
                        }
                    }
                    match &*clubs.read() {
                        Some(Ok(list)) => {
                            let needle = q.read().to_lowercase();
                            let filtered: Vec<_> = list.iter()
                                .filter(|c| needle.is_empty()
                                    || c.name.to_lowercase().contains(&needle)
                                    || c.city.to_lowercase().contains(&needle)
                                    || c.code.to_lowercase().contains(&needle))
                                .collect();
                            if filtered.is_empty() {
                                rsx! { p { class: "page-empty", "Aucun club ne correspond." } }
                            } else {
                                rsx! {
                                    div { class: "page-grid",
                                        for c in filtered {
                                            ClubCard {
                                                key: "{c.id}",
                                                club: c.clone(),
                                                avec_lien: peut_voir_fiche_club(&auth.read(), c.id),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Some(Err(e)) => rsx! { p { class: "page-error", "Erreur : {e}" } },
                        None => rsx! { p { class: "page-empty", "Chargement…" } },
                    }
                }
            }
        }
    }
}
