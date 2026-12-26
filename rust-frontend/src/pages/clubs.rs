//! Page liste des clubs — GET /clubs, recherche côté client
//!
//! Tout compte connecté voit la liste complète ; hors rôle fédération+, seule
//! la fiche de son propre club est accessible (les autres cartes ne sont pas
//! des liens — le garde de route redirigerait vers `/clubs` de toute façon).

use crate::components::layout::{EmptyState, ErrorState, Loading, PageShell};
use crate::hooks::use_auth::{use_auth, AuthState};
use crate::services::api::ApiService;
use crate::utils::labels::divisions_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use palet_shared::{Club, UserRole};
use std::collections::HashMap;
use uuid::Uuid;

/// Hors rôle fédération+, seul le détail de son propre club est accessible.
fn peut_voir_fiche_club(auth: &AuthState, club_id: Uuid) -> bool {
    auth.user
        .as_ref()
        .map(|u| u.role.at_least(UserRole::Federation) || u.club_id == Some(club_id))
        .unwrap_or(false)
}

/// Carte club : lien vers la fiche détail si l'utilisateur y a accès,
/// simple carte sinon. `league_nom` est résolu par la page parente depuis
/// `club.league_id` (référentiel des ligues, migration 0018).
#[component]
fn ClubCard(club: Club, league_nom: String, avec_lien: bool) -> Element {
    let divisions_text = if club.divisions.is_empty() {
        "Aucune division".to_string()
    } else {
        divisions_label(&club.divisions)
    };
    let contenu = rsx! {
        h3 { "{club.name}" }
        p { class: "muted", "{club.code} — {club.city} ({league_nom})" }
        p { class: "muted", "Divisions : {divisions_text}" }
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
    let clubs = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_clubs().await }
        }
    });
    // Référentiel des ligues : résout `league_id` → nom affiché.
    let leagues = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_leagues().await }
        }
    });
    let league_names: HashMap<Uuid, String> = match &*leagues.read() {
        Some(Ok(ls)) => league_name_map(ls),
        _ => HashMap::new(),
    };

    rsx! {
        PageShell {
            title: "Clubs".to_string(),
            subtitle: "Les clubs affiliés du palet en Deux-Sèvres.".to_string(),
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
                        rsx! { EmptyState { message: "Aucun club ne correspond.".to_string() } }
                    } else {
                        rsx! {
                            div { class: "page-grid",
                                for c in filtered {
                                    ClubCard {
                                        key: "{c.id}",
                                        club: c.clone(),
                                        league_nom: league_name(&league_names, &c.league_id).to_string(),
                                        avec_lien: peut_voir_fiche_club(&auth.read(), c.id),
                                    }
                                }
                            }
                        }
                    }
                }
                Some(Err(e)) => rsx! { ErrorState { error: e.clone() } },
                None => rsx! { Loading {} },
            }
        }
    }
}
