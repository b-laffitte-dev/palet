//! Page recherche globale — GET /recherche?q= (route /recherche/:q)

use crate::components::layout::{EmptyState, ErrorState, PageShell};
use crate::services::api::ApiService;
use crate::utils::format::format_date_fr;
use crate::utils::labels::divisions_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;

#[component]
pub fn Recherche(q: String) -> Element {
    let api = ApiService::new();
    let query = q.clone();
    let results = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let q = query.clone();
            async move { api.search(&q).await }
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
            title: "Recherche".to_string(),
            subtitle: format!("Résultats pour « {q} »"),
            match &*results.read() {
                Some(Ok(r)) => rsx! {
                    div { class: "page-detail",
                        if !r.clubs.is_empty() {
                            section {
                                h2 { class: "page-title", "Clubs ({r.clubs.len()})" }
                                div { class: "page-grid",
                                    for c in &r.clubs {
                                        Link { to: "/clubs/{c.id}", key: "{c.id}", class: "page-card",
                                            h3 { "{c.name}" }
                                            p { class: "muted", "{c.code} — {c.city} ({league_name(&league_names, &c.league_id)})" }
                                            if !c.divisions.is_empty() {
                                                p { class: "muted",
                                                    "Divisions : "
                                                    {divisions_label(&c.divisions)}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if !r.players.is_empty() {
                            section {
                                h2 { class: "page-title", "Joueurs ({r.players.len()})" }
                                div { class: "page-grid",
                                    for p in &r.players {
                                        Link { to: "/joueurs/{p.id}", key: "{p.id}", class: "page-card",
                                            h3 { "{p.full_name}" }
                                            p { class: "muted", "{p.category} · licence {p.license_number}" }
                                        }
                                    }
                                }
                            }
                        }
                        if !r.teams.is_empty() {
                            section {
                                h2 { class: "page-title", "Équipes ({r.teams.len()})" }
                                div { class: "page-grid",
                                    for t in &r.teams {
                                        div { key: "{t.id}", class: "page-card",
                                            h3 { "{t.name}" }
                                            p { class: "muted", "{t.status:?}" }
                                        }
                                    }
                                }
                            }
                        }
                        if !r.competitions.is_empty() {
                            section {
                                h2 { class: "page-title", "Compétitions ({r.competitions.len()})" }
                                div { class: "page-grid",
                                    for c in &r.competitions {
                                        Link { to: "/tournois/{c.id}", key: "{c.id}", class: "page-card",
                                            h3 { "{c.name}" }
                                            p { class: "muted", "{c.season} · {c.registered_teams} équipes" }
                                        }
                                    }
                                }
                            }
                        }
                        if !r.news.is_empty() {
                            section {
                                h2 { class: "page-title", "Actualités ({r.news.len()})" }
                                div { class: "page-grid",
                                    for a in &r.news {
                                        Link { to: "/actualites/{a.id}", key: "{a.id}", class: "page-card",
                                            span { class: "badge", "{a.category}" }
                                            h3 { "{a.title}" }
                                            if let Some(published) = &a.published_at {
                                                p { class: "muted", "Publié le {format_date_fr(published)}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if r.clubs.is_empty() && r.players.is_empty() && r.teams.is_empty()
                            && r.competitions.is_empty() && r.news.is_empty() {
                            EmptyState { message: format!("Aucun résultat pour « {q} ».") }
                        }
                    }
                },
                Some(Err(e)) => rsx! { ErrorState { error: e.clone() } },
                None => rsx! { EmptyState { message: "Recherche en cours…".to_string() } },
            }
        }
    }
}
