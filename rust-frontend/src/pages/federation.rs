//! Espace fédéral — gestion des divisions départementales.
//!
//! Les divisions (D1, D2, D3…) affichées en onglets sur la home sont
//! dynamiques : on peut en ajouter autant que souhaité ici, et les supprimer.

use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::home::model::HOME_LEAGUE;
use crate::components::layout::PageShell;
use crate::hooks::use_auth::use_auth;
use crate::services::api::ApiService;
use crate::utils::format::current_season;
use dioxus::prelude::*;
use palet_shared::{CreateDivisionRequest, UserRole};
use time::OffsetDateTime;

/// Page component
#[component]
pub fn Federation() -> Element {
    let api = ApiService::new();
    // Espace fédéral : la liste des divisions est en lecture seule pour tout
    // compte connecté ; la gestion (ajout/suppression) est réservée au rôle
    // fédération+ (le backend refuse de toute façon, AdminUser requis).
    let auth_state = use_auth();
    let (connected, can_manage) = {
        let a = auth_state.read();
        let can_manage = a
            .user
            .as_ref()
            .map(|u| u.role.at_least(UserRole::Federation))
            .unwrap_or(false);
        (a.is_authenticated(), can_manage)
    };
    // Référentiel des ligues : résout le nom « Deux-Sèvres » en league_id
    // (migration 0018, hiérarchie Fédération → Ligue → Division).
    let leagues = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_leagues().await }
        }
    });
    let home_league_id = use_memo(move || match &*leagues.read() {
        Some(Ok(list)) => list.iter().find(|l| l.name == HOME_LEAGUE).map(|l| l.id),
        _ => None,
    });
    let divisions = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move {
                match home_league_id() {
                    Some(league_id) => api.get_divisions(Some(league_id)).await,
                    None => Ok(Vec::new()),
                }
            }
        }
    });
    let mut new_name = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut busy = use_signal(|| false);

    let api_form = api.clone();
    let on_submit = move |evt: FormEvent| {
        evt.prevent_default();
        let name = new_name.read().clone();
        if name.trim().is_empty() {
            message.set("Indiquez un nom de division (ex. D4).".to_string());
            return;
        }
        let Some(league_id) = home_league_id() else {
            message.set(format!(
                "Ligue « {HOME_LEAGUE} » introuvable : créez-la dans l'espace admin (onglet Ligues)."
            ));
            return;
        };
        busy.set(true);
        message.set(String::new());
        let api = api_form.clone();
        let mut divisions = divisions;
        spawn(async move {
            let request = CreateDivisionRequest {
                name,
                league_id,
                season: current_season(&OffsetDateTime::now_utc()),
            };
            match api.create_division(&request).await {
                Ok(d) => {
                    new_name.set(String::new());
                    message.set(format!("Division {} ajoutée.", d.name));
                }
                Err(e) => message.set(e),
            }
            busy.set(false);
            divisions.restart();
        });
    };

    rsx! {
        PageShell {
            h1 { class: "text-heading-xl font-bold text-white uppercase tracking-wide mb-8", "Espace fédéral" }
                    p { class: "text-brand-green-200 mb-8",
                        "Gestion des divisions départementales — {HOME_LEAGUE} (79). "
                        "Chaque division ajoutée apparaît comme onglet sur la page d'accueil."
                    }
                    if connected {
                        section { class: "fed-panel",
                        h2 { class: "text-white font-bold mb-4", "Divisions" }
                        match &*divisions.read() {
                            Some(Ok(list)) if !list.is_empty() => {
                                let list = list.clone();
                                rsx! {
                                    ul { class: "fed-list",
                                        for d in list {
                                            li { key: "{d.id}", class: "fed-item",
                                                span { class: "fed-item-name", "{d.name}" }
                                                span { class: "fed-item-season", "Saison {d.season}" }
                                                if can_manage {
                                                    Button {
                                                        variant: ButtonVariant::Danger,
                                                        size: ButtonSize::S,
                                                        onclick: {
                                                            let api = api.clone();
                                                            move |_| {
                                                                let api = api.clone();
                                                                let mut divisions = divisions;
                                                                spawn(async move {
                                                                    match api.delete_division(d.id).await {
                                                                        Ok(_) => message.set("Division supprimée.".to_string()),
                                                                        Err(e) => message.set(format!("Suppression impossible : {e}")),
                                                                    }
                                                                    divisions.restart();
                                                                });
                                                            }
                                                        },
                                                        "Supprimer"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                            Some(Ok(_)) => rsx! {
                                p { class: "text-brand-green-200 mb-4", "Aucune division pour le moment." }
                            },
                            Some(Err(e)) => rsx! {
                                p { class: "fed-error mb-4", "Erreur de chargement : {e}" }
                            },
                            None => rsx! {
                                p { class: "text-brand-green-200 mb-4", "Chargement…" }
                            },
                        }
                        if can_manage {
                            form { class: "fed-form", onsubmit: on_submit,
                                input {
                                    class: "fed-input",
                                    r#type: "text",
                                    placeholder: "Nouvelle division (ex. D4)",
                                    maxlength: 12,
                                    value: "{new_name}",
                                    oninput: move |evt: FormEvent| new_name.set(evt.value()),
                                }
                                Button {
                                    variant: ButtonVariant::Primary,
                                    r#type: "submit".to_string(),
                                    disabled: busy(),
                                    "Ajouter"
                                }
                            }
                            if !message.read().is_empty() {
                                p { class: "text-brand-green-200 text-sm mt-2", "{message}" }
                            }
                        } else {
                            p { class: "muted text-sm mt-2",
                                "Gestion des divisions réservée à la fédération."
                            }
                        }
                        }
                    } else {
                        section { class: "fed-panel",
                            h2 { class: "text-white font-bold mb-2", "Divisions" }
                            p { class: "text-brand-green-200",
                                "Réservée aux utilisateurs connectés. "
                                Link { to: "/connexion", class: "text-brand-orange-300 underline", "Connectez-vous" }
                                " pour consulter les divisions."
                            }
                        }
                    }
                    section { class: "fed-panel",
                        h2 { class: "text-white font-bold mb-2", "Services FNSMR" }
                        p { class: "text-brand-green-200 mb-4",
                            "Accès aux outils nationaux de la Fédération Nationale du Sport en Milieu Rural."
                        }
                        div { class: "fed-links",
                            a {
                                class: "fed-link-card",
                                href: "https://www.gestaffil.org/",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                p { class: "fed-link-title", "Gestaffil — Affiliations" }
                                p { class: "fed-link-desc",
                                    "Gestion des licences et affiliations des clubs et des licenciés FNSMR."
                                }
                                span { class: "fed-link-cta", "Accéder à Gestaffil →" }
                            }
                            a {
                                class: "fed-link-card",
                                href: "https://www.le-palet.com/",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                p { class: "fed-link-title", "Fédération FNSMR" }
                                p { class: "fed-link-desc",
                                    "Actualités, règlements et informations nationales du palet fonte sur plomb."
                                }
                                span { class: "fed-link-cta", "Visiter le-palet.com →" }
                            }
                        }
                    }
        }
    }
}
