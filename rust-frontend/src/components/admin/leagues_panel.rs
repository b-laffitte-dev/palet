//! Panel super admin : CRUD des ligues (`/admin/leagues`).
//!
//! Une ligue est rattachée à une fédération (`federation_id`) et porte les
//! divisions, clubs et championnats via `league_id` (migration 0018 :
//! hiérarchie Fédération → Ligue → Division).

use crate::components::admin::{spawn_action, Feedback, Field, RowActions};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::read_list;
use crate::services::api::ApiService;
use crate::utils::forms::{confirm_delete, parse_uuid_opt};
use dioxus::prelude::*;
use palet_shared::{CreateLeagueRequest, Federation, League, UpdateLeagueRequest};
use uuid::Uuid;

/// Panel CRUD des ligues (départementales, ex. « Deux-Sèvres »).
#[component]
pub fn LeaguesPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_leagues().await }
        }
    });
    let feds_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_federations().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut federation_id = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<League> = read_list(&resource.read());
    let federations: Vec<Federation> = read_list(&feds_res.read());
    let federation_name = |id: Option<Uuid>| -> String {
        id.and_then(|fid| {
            federations
                .iter()
                .find(|f| f.id == fid)
                .map(|f| f.name.clone())
        })
        .unwrap_or_else(|| "—".to_string())
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() {
                feedback.set(Some((false, "Le nom est requis".to_string())));
                return;
            }
            // À la création, la fédération est requise ; en édition, le select
            // vide détache la ligue (federation_id = NULL).
            if editing().is_none() && parse_uuid_opt(&federation_id()).is_none() {
                feedback.set(Some((false, "Sélectionnez une fédération".to_string())));
                return;
            }
            let api = api.clone();
            let editing_id = editing();
            let req = (name(), federation_id());
            spawn_action(
                busy,
                feedback,
                version,
                async move {
                    feedback.set(None);
                    if let Some(id) = editing_id {
                        // Select vide = détacher de la fédération (NULL).
                        let federation_id = match parse_uuid_opt(&req.1) {
                            Some(fid) => Some(Some(fid)),
                            None => Some(None),
                        };
                        api.admin_update_league(
                            id,
                            &UpdateLeagueRequest {
                                name: Some(req.0),
                                federation_id,
                            },
                        )
                        .await
                        .map(|l| format!("« {} » mise à jour", l.name))
                    } else {
                        match parse_uuid_opt(&req.1) {
                            Some(fed_id) => api
                                .admin_create_league(&CreateLeagueRequest {
                                    name: req.0,
                                    federation_id: fed_id,
                                })
                                .await
                                .map(|l| format!("« {} » créée", l.name)),
                            None => Err("Sélectionnez une fédération".to_string()),
                        }
                    }
                },
                move || {
                    editing.set(None);
                    name.set(String::new());
                    federation_id.set(String::new());
                },
            );
        }
    };

    let cancel_edit = move |_| {
        editing.set(None);
        name.set(String::new());
        federation_id.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Ligues ({items.len()})" }
            if federations.is_empty() {
                p { class: "page-error", "Créez d'abord une fédération (onglet Fédérations) avant de créer une ligue." }
            }

            form { class: "grid grid-cols-1 md:grid-cols-3 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom * (ex. Deux-Sèvres)",
                    input {
                        class: "page-input w-full",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                        required: true,
                    }
                }
                Field { label: "Fédération *",
                    select {
                        class: "page-input w-full",
                        value: "{federation_id}",
                        onchange: move |e| federation_id.set(e.value()),
                        option { value: "", "— aucune —" }
                        for f in federations.clone() {
                            option { key: "{f.id}", value: "{f.id}", "{f.name}" }
                        }
                    }
                }
                div { class: "flex items-end gap-2",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::S,
                        disabled: busy() || name().trim().is_empty(),
                        r#type: "submit".to_string(),
                        if editing().is_some() { "Enregistrer" } else { "Créer" }
                    }
                    if editing().is_some() {
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::S, onclick: cancel_edit, "Annuler" }
                    }
                }
            }

            Feedback { feedback: feedback() }

            if items.is_empty() {
                p { class: "page-empty", "Aucune ligue." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead {
                            tr { th { "Nom" } th { "Fédération" } th { "" } }
                        }
                        tbody {
                            for l in items.clone() {
                                tr { key: "{l.id}",
                                    td { "{l.name}" }
                                    td { "{federation_name(l.federation_id)}" }
                                    RowActions {
                                        on_edit: {
                                            let l = l.clone();
                                            move |_| {
                                                editing.set(Some(l.id));
                                                name.set(l.name.clone());
                                                federation_id.set(
                                                    l.federation_id.map(|f| f.to_string()).unwrap_or_default()
                                                );
                                            }
                                        },
                                        on_delete: {
                                            let api = api.clone();
                                            let l = l.clone();
                                            move |_| {
                                                if !confirm_delete("la ligue", &l.name) {
                                                    return;
                                                }
                                                let api = api.clone();
                                                let id = l.id;
                                                let label = l.name.clone();
                                                spawn_action(
                                                    busy,
                                                    feedback,
                                                    version,
                                                    async move {
                                                        api.admin_delete_league(id)
                                                            .await
                                                            .map(|_| format!("« {label} » supprimée"))
                                                    },
                                                    || {},
                                                );
                                            }
                                        },
                                        busy: busy(),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
