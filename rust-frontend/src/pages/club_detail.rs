//! Fiche club — GET /clubs/{id} + équipes (GET /equipes?club_id=) + joueurs (GET /joueurs?club_id=)

use crate::components::layout::{EmptyState, ErrorState, Loading, PageShell};
use crate::services::api::ApiService;
use crate::utils::format::format_date_fr;
use crate::utils::labels::divisions_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;

#[component]
pub fn ClubDetail(id: String) -> Element {
    let api = ApiService::new();
    let club_id = Uuid::parse_str(&id).ok();
    let club = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            async move {
                match Uuid::parse_str(&id) {
                    Ok(u) => api.get_club(u.to_string()).await,
                    Err(_) => Err("Identifiant de club invalide".to_string()),
                }
            }
        }
    });
    let teams = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move {
                match club_id {
                    Some(c) => api.get_equipes(Some(c), None).await,
                    None => Ok(Vec::new()),
                }
            }
        }
    });
    let stats = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move {
                match club_id {
                    Some(c) => api.get_club_stats(c).await,
                    None => Err("Identifiant invalide".to_string()),
                }
            }
        }
    });
    let players = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move {
                match club_id {
                    Some(c) => api.get_joueurs(None, Some(c), None).await,
                    None => Ok(Vec::new()),
                }
            }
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
            match &*club.read() {
                        Some(Ok(c)) => {
                            let address = c.address.clone().unwrap_or_else(|| "—".to_string());
                            let email = c.contact_email.clone().unwrap_or_else(|| "—".to_string());
                            let phone = c.contact_phone.clone().unwrap_or_else(|| "—".to_string());
                            let website = c.website.clone().unwrap_or_else(|| "—".to_string());
                            let divisions_text = if c.divisions.is_empty() {
                                "Aucune".to_string()
                            } else {
                                divisions_label(&c.divisions)
                            };
                            rsx! {
                            h1 { class: "page-title", "{c.name}" }
                            p { class: "page-sub", "{c.code} — {c.city} {c.postal_code.clone().unwrap_or_default()} · {league_name(&league_names, &c.league_id)}" }
                            p { class: "page-sub", "Divisions : {divisions_text}" }
                            div { class: "page-detail",
                                section { class: "page-card",
                                    h3 { "Statistiques" }
                                    match &*stats.read() {
                                        Some(Ok(st)) => rsx! {
                                            dl { class: "kv",
                                                dt { "Équipes" } dd { "{st.teams_count}" }
                                                dt { "Joueurs" } dd { "{st.players_count}" }
                                                dt { "Matchs joués" } dd { "{st.matches_played}" }
                                                dt { "Victoires" } dd { "{st.wins}" }
                                                dt { "Défaites" } dd { "{st.losses}" }
                                                dt { "Points marqués" } dd { "{st.points_for}" }
                                                dt { "Taux de victoire" } dd { "{(st.win_rate * 100.0):.0} %" }
                                            }
                                        },
                                        Some(Err(_)) => rsx! { p { class: "muted", "Stats indisponibles" } },
                                        None => rsx! { p { class: "muted", "Chargement…" } },
                                    }
                                }
                                section { class: "page-card",
                                    h3 { "Informations" }
                                    dl { class: "kv",
                                        dt { "Adresse" } dd { "{address}" }
                                        dt { "Contact" } dd { "{email}" }
                                        dt { "Téléphone" } dd { "{phone}" }
                                        dt { "Site web" } dd { "{website}" }
                                        dt { "Statut" } dd { "{c.status:?}" }
                                    }
                                }
                                section {
                                    h2 { class: "page-title", "Équipes ({c.teams_count})" }
                                    match &*teams.read() {
                                        Some(Ok(list)) if !list.is_empty() => rsx! {
                                            div { class: "page-grid",
                                                for t in list {
                                                    div { key: "{t.id}", class: "page-card",
                                                        h3 { "{t.name}" }
                                                        p { class: "muted", "{t.status:?} — {t.stats.wins}V / {t.stats.losses}D, {t.stats.points} pts" }
                                                    }
                                                }
                                            }
                                        },
                                        Some(Ok(_)) => rsx! { EmptyState { message: "Aucune équipe.".to_string() } },
                                        Some(Err(e)) => rsx! { ErrorState { error: e.clone(), prefix: "Erreur équipes".to_string() } },
                                        None => rsx! { Loading {} },
                                    }
                                }
                                section {
                                    h2 { class: "page-title", "Joueurs ({c.players_count})" }
                                    match &*players.read() {
                                        Some(Ok(list)) if !list.is_empty() => rsx! {
                                            div { class: "page-grid",
                                                for p in list {
                                                    Link { to: "/joueurs/{p.id}", key: "{p.id}", class: "page-card",
                                                        h3 { "{p.full_name}" }
                                                        p { class: "muted", "{p.category} · licence {p.license_number} ({p.license_status:?})" }
                                                        p { class: "muted", "inscrit le {format_date_fr(&p.registration_date)}" }
                                                    }
                                                }
                                            }
                                        },
                                        Some(Ok(_)) => rsx! { EmptyState { message: "Aucun joueur.".to_string() } },
                                        Some(Err(e)) => rsx! { ErrorState { error: e.clone(), prefix: "Erreur joueurs".to_string() } },
                                        None => rsx! { Loading {} },
                                    }
                                }
                            }
                        }
                        },
                    Some(Err(e)) => rsx! { ErrorState { error: e.clone(), prefix: "Club introuvable".to_string() } },
                    None => rsx! { Loading {} },
            }
        }
    }
}
