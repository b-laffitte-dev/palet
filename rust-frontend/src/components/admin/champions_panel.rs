//! Panel super admin : CRUD des championnats (`/admin/championnats`).

use crate::components::admin::{spawn_action, Feedback, Field, RowActions};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::read_list;
use crate::services::api::ApiService;
use crate::utils::forms::{confirm_delete, empty_to_none, parse_uuid_opt};
use crate::utils::labels::competition_status_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use palet_shared::{
    Championship, ClassificationPrimary, ClassificationRules, ClassificationSecondary,
    ClassificationTertiary, CompetitionStatus, CreateChampionshipRequest, League,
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
    let leagues_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_leagues().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut season = use_signal(|| "2026-2027".to_string());
    let mut league_id = use_signal(String::new);
    let mut divisions = use_signal(|| "D1".to_string());
    let mut total_journees = use_signal(|| "10".to_string());
    let mut status = use_signal(|| "pending".to_string());
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Championship> = read_list(&resource.read());
    let leagues: Vec<League> = read_list(&leagues_res.read());
    let league_names = league_name_map(&leagues);

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let Some(league_uuid) = parse_uuid_opt(&league_id()) else {
                feedback.set(Some((false, "Sélectionnez une ligue".to_string())));
                return;
            };
            if name().trim().is_empty() || season().trim().is_empty() {
                feedback.set(Some((false, "Nom et saison sont requis".to_string())));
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
            let editing_id = editing();
            let req = (
                name(),
                code(),
                season(),
                league_uuid,
                divs,
                journees,
                status_parsed,
            );
            spawn_action(
                busy,
                feedback,
                version,
                async move {
                    feedback.set(None);
                    let rules = ClassificationRules {
                        primary: ClassificationPrimary::Points,
                        secondary: ClassificationSecondary::Diff,
                        tertiary: ClassificationTertiary::PointsFor,
                    };
                    if let Some(id) = editing_id {
                        api.admin_update_championship(
                            id,
                            &UpdateChampionshipRequest {
                                name: Some(req.0),
                                code: empty_to_none(&req.1),
                                season: Some(req.2),
                                description: None,
                                league_id: Some(req.3),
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
                            league_id: req.3,
                            divisions: req.4,
                            total_journees: req.5,
                            journee_duration: None,
                            classification_rules: rules,
                            organizer_id,
                        })
                        .await
                        .map(|c| format!("« {} » créé", c.name))
                    }
                },
                move || {
                    editing.set(None);
                    name.set(String::new());
                    code.set(String::new());
                    league_id.set(String::new());
                    divisions.set("D1".to_string());
                    total_journees.set("10".to_string());
                    status.set("pending".to_string());
                },
            );
        }
    };

    let cancel_edit = move |_| {
        editing.set(None);
        name.set(String::new());
        code.set(String::new());
        league_id.set(String::new());
        divisions.set("D1".to_string());
        total_journees.set("10".to_string());
        status.set("pending".to_string());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Championnats ({items.len()})" }
            if leagues.is_empty() {
                p { class: "page-error", "Créez d'abord une ligue (onglet Ligues) avant de créer un championnat." }
            }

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
                    select {
                        class: "page-input w-full",
                        value: "{league_id}",
                        onchange: move |e| league_id.set(e.value()),
                        required: true,
                        option { value: "", "— choisir —" }
                        for l in leagues.clone() {
                            option { key: "{l.id}", value: "{l.id}", "{l.name}" }
                        }
                    }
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

            Feedback { feedback: feedback() }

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
                                    td { "{league_name(&league_names, &c.league_id)}" }
                                    td { "{c.divisions.join(\", \")}" }
                                    td { "{c.total_journees}" }
                                    td { "{competition_status_label(&c.status)}" }
                                    RowActions {
                                        on_edit: {
                                            let c = c.clone();
                                            move |_| {
                                                editing.set(Some(c.id));
                                                name.set(c.name.clone());
                                                code.set(c.code.clone().unwrap_or_default());
                                                season.set(c.season.clone());
                                                league_id.set(c.league_id.to_string());
                                                divisions.set(c.divisions.join(", "));
                                                total_journees.set(c.total_journees.to_string());
                                                status.set(c.status.as_str().to_string());
                                            }
                                        },
                                        on_delete: {
                                            let api = api.clone();
                                            let c = c.clone();
                                            move |_| {
                                                if !confirm_delete("le championnat", &c.name) {
                                                    return;
                                                }
                                                let api = api.clone();
                                                let id = c.id;
                                                let label = c.name.clone();
                                                spawn_action(
                                                    busy,
                                                    feedback,
                                                    version,
                                                    async move {
                                                        api.admin_delete_championship(id)
                                                            .await
                                                            .map(|_| format!("« {label} » supprimé"))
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
