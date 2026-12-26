//! Panel super admin : CRUD des divisions (`/admin/divisions`).

use crate::components::admin::{spawn_action, Feedback, Field, RowActions};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::read_list;
use crate::services::api::ApiService;
use crate::utils::forms::confirm_delete;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use palet_shared::{CreateDivisionRequest, Division, League, UpdateDivisionRequest};
use uuid::Uuid;

/// Panel CRUD des divisions départementales (D1, D2… par ligue et saison).
///
/// Depuis la migration 0018, une division est rattachée à une ligue
/// (`league_id`) : le formulaire propose un select alimenté par le
/// référentiel des ligues.
#[component]
pub fn DivisionsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_divisions().await }
        }
    });
    let leagues_resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_leagues().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut league_id = use_signal(String::new);
    let mut season = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Division> = read_list(&resource.read());
    let leagues: Vec<League> = read_list(&leagues_resource.read());
    let league_names = league_name_map(&leagues);

    let submit = {
        let api = api.clone();
        let league_names = league_names.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let Ok(league_uuid) = Uuid::parse_str(&league_id()) else {
                feedback.set(Some((false, "Choisissez une ligue".to_string())));
                return;
            };
            if name().trim().is_empty() || season().trim().is_empty() {
                feedback.set(Some((
                    false,
                    "Nom, ligue et saison sont requis".to_string(),
                )));
                return;
            }
            let api = api.clone();
            let league_names = league_names.clone();
            let editing_id = editing();
            let req = (name(), league_uuid, season());
            spawn_action(
                busy,
                feedback,
                version,
                async move {
                    feedback.set(None);
                    if let Some(id) = editing_id {
                        api.admin_update_division(
                            id,
                            &UpdateDivisionRequest {
                                name: Some(req.0),
                                league_id: Some(req.1),
                                season: Some(req.2),
                            },
                        )
                        .await
                        .map(|d| format!("{} mise à jour", d.name))
                    } else {
                        api.admin_create_division(&CreateDivisionRequest {
                            name: req.0,
                            league_id: req.1,
                            season: req.2,
                        })
                        .await
                        .map(|d| {
                            format!(
                                "{} créée ({} / {})",
                                d.name,
                                league_name(&league_names, &d.league_id),
                                d.season
                            )
                        })
                    }
                },
                move || {
                    editing.set(None);
                    name.set(String::new());
                    league_id.set(String::new());
                    season.set(String::new());
                },
            );
        }
    };

    let cancel_edit = move |_| {
        editing.set(None);
        name.set(String::new());
        league_id.set(String::new());
        season.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Divisions ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom * (ex. D4)",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Ligue *",
                    select {
                        class: "page-input w-full",
                        value: "{league_id}",
                        onchange: move |e| league_id.set(e.value()),
                        required: true,
                        option { value: "", "— Choisir une ligue —" }
                        for l in leagues.iter() {
                            option { key: "{l.id}", value: "{l.id}", "{l.name}" }
                        }
                    }
                }
                Field { label: "Saison * (ex. 2026-2027)",
                    input { class: "page-input w-full", value: "{season}", oninput: move |e| season.set(e.value()), required: true }
                }
                div { class: "flex items-end gap-2",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::S,
                        disabled: busy(),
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
                p { class: "page-empty", "Aucune division." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Ligue" } th { "Saison" } th { "Position" } th { "" } } }
                        tbody {
                            for d in items.clone() {
                                tr { key: "{d.id}",
                                    td { "{d.name}" }
                                    td { "{league_name(&league_names, &d.league_id)}" }
                                    td { "{d.season}" }
                                    td { "{d.position}" }
                                    RowActions {
                                        on_edit: {
                                            let d = d.clone();
                                            move |_| {
                                                editing.set(Some(d.id));
                                                name.set(d.name.clone());
                                                league_id.set(d.league_id.to_string());
                                                season.set(d.season.clone());
                                            }
                                        },
                                        on_delete: {
                                            let api = api.clone();
                                            let d = d.clone();
                                            let league_names = league_names.clone();
                                            move |_| {
                                                if !confirm_delete("la division", &d.name) {
                                                    return;
                                                }
                                                let api = api.clone();
                                                let id = d.id;
                                                let label = format!(
                                                    "{} {} {}",
                                                    d.name,
                                                    league_name(&league_names, &d.league_id),
                                                    d.season
                                                );
                                                spawn_action(
                                                    busy,
                                                    feedback,
                                                    version,
                                                    async move {
                                                        api.admin_delete_division(id)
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
