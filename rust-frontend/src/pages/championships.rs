//! Page liste des championnats — GET /championnats, recherche côté client

use crate::components::layout::{EmptyState, ErrorState, Loading, PageShell};
use crate::services::api::ApiService;
use crate::utils::labels::competition_status_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use std::collections::HashMap;

/// Libellé des divisions ("D1, D2") — le littéral ", " vit hors du rsx.
fn divisions_label(divisions: &[String]) -> String {
    divisions.join(", ")
}

#[component]
pub fn Championnats() -> Element {
    let api = ApiService::new();
    let mut q = use_signal(String::new);
    let championships = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_championships().await }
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

    rsx! {
        PageShell {
            title: "Championnats".to_string(),
            subtitle: "Les championnats départementaux du palet en Deux-Sèvres.".to_string(),
            div { class: "page-filters",
                input {
                    class: "page-input",
                    r#type: "search",
                    placeholder: "Rechercher un championnat, un département…",
                    value: "{q}",
                    oninput: move |evt: FormEvent| q.set(evt.value()),
                }
            }
            match &*championships.read() {
                Some(Ok(list)) => {
                    let league_names: HashMap<_, _> = match &*leagues.read() {
                        Some(Ok(ls)) => league_name_map(ls),
                        _ => HashMap::new(),
                    };
                    let needle = q.read().to_lowercase();
                    let filtered: Vec<_> = list.iter()
                        .filter(|c| needle.is_empty()
                            || c.name.to_lowercase().contains(&needle)
                            || league_name(&league_names, &c.league_id).to_lowercase().contains(&needle)
                            || c.season.to_lowercase().contains(&needle))
                        .collect();
                    if filtered.is_empty() {
                        rsx! { EmptyState { message: "Aucun championnat ne correspond.".to_string() } }
                    } else {
                        rsx! {
                            div { class: "page-grid",
                                for c in filtered {
                                    Link { to: "/championnats/{c.id}", key: "{c.id}", class: "page-card",
                                        span { class: "badge", "{competition_status_label(&c.status)}" }
                                        h3 { "{c.name}" }
                                        p { class: "muted", "{league_name(&league_names, &c.league_id)} · saison {c.season}" }
                                        if !c.divisions.is_empty() {
                                            p { class: "muted", "Divisions : {divisions_label(&c.divisions)}" }
                                        }
                                        if let Some(j) = c.current_journee {
                                            p { class: "muted", "Journée {j} / {c.total_journees}" }
                                        }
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
