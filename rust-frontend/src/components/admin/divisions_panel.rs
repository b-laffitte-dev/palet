//! Panel super admin : CRUD des divisions (`/admin/divisions`).

use crate::components::admin::{confirm_delete, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{CreateDivisionRequest, Division, UpdateDivisionRequest};
use uuid::Uuid;

/// Panel CRUD des divisions départementales (D1, D2… par ligue et saison).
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

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut league = use_signal(String::new);
    let mut season = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Division> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() || league().trim().is_empty() || season().trim().is_empty()
            {
                feedback.set(Some((
                    false,
                    "Nom, ligue et saison sont requis".to_string(),
                )));
                return;
            }
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut league = league;
            let mut season = season;
            let editing_id = editing();
            let req = (name(), league(), season());
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_division(
                        id,
                        &UpdateDivisionRequest {
                            name: Some(req.0),
                            league: Some(req.1),
                            season: Some(req.2),
                        },
                    )
                    .await
                    .map(|d| format!("{} mise à jour", d.name))
                } else {
                    api.admin_create_division(&CreateDivisionRequest {
                        name: req.0,
                        league: req.1,
                        season: req.2,
                    })
                    .await
                    .map(|d| format!("{} créée ({} / {})", d.name, d.league, d.season))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        name.set(String::new());
                        league.set(String::new());
                        season.set(String::new());
                    }
                    Err(e) => feedback.set(Some((false, e))),
                }
                version.set(version() + 1);
                busy.set(false);
            });
        }
    };

    let cancel_edit = move |_| {
        editing.set(None);
        name.set(String::new());
        league.set(String::new());
        season.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Divisions ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom * (ex. D4)",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Ligue (département) *",
                    input { class: "page-input w-full", value: "{league}", oninput: move |e| league.set(e.value()), required: true }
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

            if let Some((ok, msg)) = &*feedback.read() {
                p { class: if *ok { "page-sub" } else { "page-error" }, "{msg}" }
            }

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
                                    td { "{d.league}" }
                                    td { "{d.season}" }
                                    td { "{d.position}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let d = d.clone();
                                                move |_| {
                                                    editing.set(Some(d.id));
                                                    name.set(d.name.clone());
                                                    league.set(d.league.clone());
                                                    season.set(d.season.clone());
                                                }
                                            },
                                            "Modifier"
                                        }
                                        Button {
                                            variant: ButtonVariant::Danger,
                                            size: ButtonSize::S,
                                            disabled: busy(),
                                            onclick: {
                                                let api = api.clone();
                                                let d = d.clone();
                                                move |_| {
                                                    if !confirm_delete("la division", &d.name) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = d.id;
                                                    let label = format!("{} {} {}", d.name, d.league, d.season);
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_division(id).await {
                                                            Ok(_) => feedback.set(Some((true, format!("« {label} » supprimée")))),
                                                            Err(e) => feedback.set(Some((false, e))),
                                                        }
                                                        version.set(version() + 1);
                                                        busy.set(false);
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
                }
            }
        }
    }
}
