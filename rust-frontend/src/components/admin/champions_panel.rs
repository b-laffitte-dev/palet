//! Panel super admin : CRUD des championnats (`/admin/championnats`).

use crate::components::admin::{confirm_delete, empty_to_none, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use crate::utils::labels::competition_status_label;
use dioxus::prelude::*;
use palet_shared::{
    Championship, ClassificationPrimary, ClassificationRules, ClassificationSecondary,
    ClassificationTertiary, CompetitionStatus, CreateChampionshipRequest,
    UpdateChampionshipRequest,
};
use uuid::Uuid;

/// Panel CRUD des championnats de ligue.
#[component]
pub fn ChampionsPanel(organizer_id: Uuid) -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_championships().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut season = use_signal(|| "2026-2027".to_string());
    let mut league = use_signal(|| "Deux-Sèvres".to_string());
    let mut divisions = use_signal(|| "D1".to_string());
    let mut total_journees = use_signal(|| "10".to_string());
    let mut status = use_signal(|| "pending".to_string());
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Championship> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() || season().trim().is_empty() || league().trim().is_empty()
            {
                feedback.set(Some((
                    false,
                    "Nom, saison et ligue sont requis".to_string(),
                )));
                return;
            }
            let journees: i32 = total_journees().trim().parse().unwrap_or(0);
            if journees < 1 {
                feedback.set(Some((
                    false,
                    "Le nombre de journées doit être >= 1".to_string(),
                )));
                return;
            }
            let divs: Vec<String> = divisions()
                .split(',')
                .map(|s| s.trim().to_uppercase())
                .filter(|s| !s.is_empty())
                .collect();
            if divs.is_empty() {
                feedback.set(Some((false, "Au moins une division (ex. D1)".to_string())));
                return;
            }
            let status_parsed: CompetitionStatus =
                status().parse().unwrap_or(CompetitionStatus::Pending);
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut code = code;
            let season = season;
            let league = league;
            let mut divisions = divisions;
            let mut total_journees = total_journees;
            let mut status = status;
            let editing_id = editing();
            let req = (
                name(),
                code(),
                season(),
                league(),
                divs,
                journees,
                status_parsed,
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let rules = ClassificationRules {
                    primary: ClassificationPrimary::Points,
                    secondary: ClassificationSecondary::Diff,
                    tertiary: ClassificationTertiary::PointsFor,
                };
                let result = if let Some(id) = editing_id {
                    api.admin_update_championship(
                        id,
                        &UpdateChampionshipRequest {
                            name: Some(req.0),
                            code: empty_to_none(&req.1),
                            season: Some(req.2),
                            description: None,
                            league: Some(req.3),
                            divisions: Some(req.4),
                            total_journees: Some(req.5),
                            journee_duration: None,
                            classification_rules: None,
                            status: Some(req.6),
                            current_journee: None,
                            current_phase: None,
                        },
                    )
                    .await
                    .map(|c| format!("« {} » mis à jour", c.name))
                } else {
                    api.admin_create_championship(&CreateChampionshipRequest {
                        name: req.0,
                        code: empty_to_none(&req.1),
                        season: req.2,
                        description: None,
                        league: req.3,
                        divisions: req.4,
                        total_journees: req.5,
                        journee_duration: None,
                        classification_rules: rules,
                        organizer_id,
                    })
                    .await
                    .map(|c| format!("« {} » créé", c.name))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        name.set(String::new());
                        code.set(String::new());
                        divisions.set("D1".to_string());
                        total_journees.set("10".to_string());
                        status.set("pending".to_string());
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
        code.set(String::new());
        divisions.set("D1".to_string());
        total_journees.set("10".to_string());
        status.set("pending".to_string());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Championnats ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Code",
                    input { class: "page-input w-full", value: "{code}", oninput: move |e| code.set(e.value()) }
                }
                Field { label: "Saison *",
                    input { class: "page-input w-full", value: "{season}", oninput: move |e| season.set(e.value()), required: true }
                }
                Field { label: "Ligue *",
                    input { class: "page-input w-full", value: "{league}", oninput: move |e| league.set(e.value()), required: true }
                }
                Field { label: "Divisions (séparées par des virgules)",
                    input { class: "page-input w-full", value: "{divisions}", oninput: move |e| divisions.set(e.value()) }
                }
                Field { label: "Nb journées",
                    input { class: "page-input w-full", r#type: "number", value: "{total_journees}", oninput: move |e| total_journees.set(e.value()) }
                }
                Field { label: "Statut",
                    select {
                        class: "page-input w-full",
                        value: "{status}",
                        onchange: move |e| status.set(e.value()),
                        for s in CompetitionStatus::ALL {
                            option { value: "{s.as_str()}", "{competition_status_label(s)}" }
                        }
                    }
                }
                div { class: "md:col-span-4 flex gap-2",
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
                p { class: "page-empty", "Aucun championnat." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Saison" } th { "Ligue" } th { "Divisions" } th { "Journées" } th { "Statut" } th { "" } } }
                        tbody {
                            for c in items.clone() {
                                tr { key: "{c.id}",
                                    td { "{c.name}" }
                                    td { "{c.season}" }
                                    td { "{c.league}" }
                                    td { "{c.divisions.join(\", \")}" }
                                    td { "{c.total_journees}" }
                                    td { "{competition_status_label(&c.status)}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let c = c.clone();
                                                move |_| {
                                                    editing.set(Some(c.id));
                                                    name.set(c.name.clone());
                                                    code.set(c.code.clone().unwrap_or_default());
                                                    season.set(c.season.clone());
                                                    league.set(c.league.clone());
                                                    divisions.set(c.divisions.join(", "));
                                                    total_journees.set(c.total_journees.to_string());
                                                    status.set(c.status.as_str().to_string());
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
                                                let c = c.clone();
                                                move |_| {
                                                    if !confirm_delete("le championnat", &c.name) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = c.id;
                                                    let label = c.name.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_championship(id).await {
                                                            Ok(_) => feedback.set(Some((true, format!("« {label} » supprimé")))),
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
