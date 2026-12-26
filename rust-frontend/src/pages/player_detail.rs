//! Fiche joueur — GET /joueurs/{id} + club associé
//!
//! La fiche club n'est demandée à l'API que si l'utilisateur y a accès
//! (fédération+, ou son propre club) : `GET /clubs/{id}` renvoie 403 sinon.

use crate::components::layout::{ErrorState, Loading, PageShell};
use crate::hooks::use_auth::use_auth;
use crate::services::api::ApiService;
use crate::utils::format::format_date_fr;
use crate::utils::labels::divisions_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use palet_shared::UserRole;
use std::collections::HashMap;
use uuid::Uuid;

#[component]
pub fn PlayerDetail(id: String) -> Element {
    let api = ApiService::new();
    let player = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            async move {
                match Uuid::parse_str(&id) {
                    Ok(u) => api.get_joueur(u).await,
                    Err(_) => Err("Identifiant invalide".to_string()),
                }
            }
        }
    });
    let stats = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            async move {
                match Uuid::parse_str(&id) {
                    Ok(u) => api.get_player_stats(u).await,
                    Err(_) => Err("Identifiant invalide".to_string()),
                }
            }
        }
    });
    let auth = use_auth();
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
    let club = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            let auth = auth;
            async move {
                let u = match Uuid::parse_str(&id) {
                    Ok(u) => u,
                    Err(_) => return Err("Identifiant invalide".to_string()),
                };
                let p = api.get_joueur(u).await?;
                // Hors fédération+, la fiche club n'est lisible que pour son
                // propre club, et seulement par un responsable de club (issue
                // #33 : un club_id forgé ne doit pas suffire) : on ne fait pas
                // l'appel API sinon (403).
                let fiche_visible = auth
                    .read()
                    .user
                    .as_ref()
                    .map(|me| {
                        me.role.at_least(UserRole::Federation)
                            || (me.role.at_least(UserRole::Club) && me.club_id == Some(p.club_id))
                    })
                    .unwrap_or(false);
                if fiche_visible {
                    api.get_club(p.club_id.to_string()).await
                } else {
                    Err("Fiche club réservée à votre club ou à la fédération".to_string())
                }
            }
        }
    });

    rsx! {
        PageShell {
            match &*player.read() {
                        Some(Ok(p)) => {
                            let alias = p.alias.clone().unwrap_or_else(|| "—".to_string());
                            rsx! {
                            h1 { class: "page-title", "{p.full_name}" }
                            p { class: "page-sub",
                                span { class: "badge", "{p.category}" }
                                "  "
                                span { class: "badge orange", "{p.license_status:?}" }
                            }
                            div { class: "page-detail",
                                section { class: "page-card",
                                    h3 { "Profil" }
                                    dl { class: "kv",
                                        dt { "Email" } dd { "{p.email}" }
                                        dt { "Âge" } dd { "{p.age} ans (né le {format_date_fr(&p.birth_date)})" }
                                        dt { "Nationalité" } dd { "{p.nationality}" }
                                        dt { "Main dominante" } dd { "{p.dominant_hand:?}" }
                                        dt { "Surnom" } dd { "{alias}" }
                                        dt { "Licence" } dd { "{p.license_number} — émise le {format_date_fr(&p.license_date)}" }
                                        dt { "Inscrit le" } dd { "{format_date_fr(&p.registration_date)}" }
                                    }
                                }
                                section { class: "page-card",
                                    h3 { "Statistiques" }
                                    match &*stats.read() {
                                        Some(Ok(st)) => rsx! {
                                            dl { class: "kv",
                                                dt { "Matchs joués" } dd { "{st.matches_played}" }
                                                dt { "Victoires" } dd { "{st.wins}" }
                                                dt { "Défaites" } dd { "{st.losses}" }
                                                dt { "Nuls" } dd { "{st.draws}" }
                                                dt { "Points marqués" } dd { "{st.points_for}" }
                                                dt { "Points encaissés" } dd { "{st.points_against}" }
                                                dt { "Moyenne/match" } dd { "{st.avg_points_for:.1}" }
                                                dt { "Taux de victoire" } dd { "{(st.win_rate * 100.0):.0} %" }
                                                dt { "Dispo déclarées" } dd { "{st.disponibilites_declarees} ({(st.taux_disponible * 100.0):.0} % disponible)" }
                                            }
                                        },
                                        Some(Err(_)) => rsx! { p { class: "muted", "Stats indisponibles" } },
                                        None => rsx! { p { class: "muted", "Chargement…" } },
                                    }
                                }
                                section { class: "page-card",
                                    h3 { "Club" }
                                    match &*club.read() {
                                        Some(Ok(c)) => rsx! {
                                            p { "{c.name} — {c.city} ({league_name(&league_names, &c.league_id)})" }
                                            if !c.divisions.is_empty() {
                                                p { class: "muted",
                                                    "Divisions : "
                                                    {divisions_label(&c.divisions)}
                                                }
                                            }
                                            Link { to: "/clubs/{c.id}", class: "text-brand-orange-300 underline", "Voir la fiche club" }
                                        },
                                        Some(Err(e)) => rsx! { p { class: "muted", "{e}" } },
                                        None => rsx! { p { class: "muted", "Chargement…" } },
                                    }
                                }
                            }
                        }
                        },
                    Some(Err(e)) => rsx! { ErrorState { error: e.clone(), prefix: "Joueur introuvable".to_string() } },
                    None => rsx! { Loading {} },
            }
        }
    }
}
