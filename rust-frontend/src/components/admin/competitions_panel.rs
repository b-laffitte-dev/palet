//! Panel super admin : CRUD des compétitions — tournois, coupes, opens
//! (`/admin/competitions`).

use crate::components::admin::{confirm_delete, empty_to_none, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use crate::utils::labels::{
    competition_category_label, competition_format_label, competition_material_label,
    competition_status_label, competition_type_label,
};
use dioxus::prelude::*;
use palet_shared::{
    CompetitionCategory, CompetitionEvent, CompetitionFormat, CompetitionMaterial, CompetitionType,
    CreateCompetitionRequest, UpdateCompetitionRequest,
};
use uuid::Uuid;

/// Panel CRUD des compétitions (tournois/coupes).
#[component]
pub fn CompetitionsPanel(organizer_id: Uuid) -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_competitions().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut competition_type = use_signal(|| "tournament".to_string());
    let mut category = use_signal(|| "doublette".to_string());
    let mut material = use_signal(|| "fonte".to_string());
    let mut season = use_signal(|| "2026-2027".to_string());
    let mut format = use_signal(|| "knockout".to_string());
    let mut location = use_signal(String::new);
    let mut max_teams = use_signal(String::new);
    let mut is_public = use_signal(|| true);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<CompetitionEvent> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() || season().trim().is_empty() {
                feedback.set(Some((false, "Nom et saison sont requis".to_string())));
                return;
            }
            let max: Option<i32> = max_teams().trim().parse().ok();
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut code = code;
            let competition_type = competition_type;
            let category = category;
            let material = material;
            let season = season;
            let format = format;
            let mut location = location;
            let mut max_teams = max_teams;
            let mut is_public = is_public;
            let editing_id = editing();
            let req = (
                name(),
                code(),
                competition_type()
                    .parse()
                    .unwrap_or(CompetitionType::Tournament),
                category().parse().unwrap_or(CompetitionCategory::Doublette),
                material().parse().unwrap_or(CompetitionMaterial::Fonte),
                season(),
                format().parse().unwrap_or(CompetitionFormat::Knockout),
                location(),
                max,
                is_public(),
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_competition(
                        id,
                        &UpdateCompetitionRequest {
                            name: Some(req.0),
                            code: empty_to_none(&req.1),
                            status: None,
                            description: None,
                            location: empty_to_none(&req.7),
                            format: Some(req.6),
                            registration_start: None,
                            registration_end: None,
                            start_date: None,
                            end_date: None,
                            max_teams: req.8,
                            fee: None,
                            is_public: Some(req.9),
                        },
                    )
                    .await
                    .map(|c| format!("« {} » mise à jour", c.name))
                } else {
                    api.admin_create_competition(&CreateCompetitionRequest {
                        name: req.0,
                        code: empty_to_none(&req.1),
                        competition_type: req.2,
                        category: req.3,
                        material: req.4,
                        season: req.5,
                        description: None,
                        location: empty_to_none(&req.7),
                        format: req.6,
                        registration_start: None,
                        registration_end: None,
                        start_date: None,
                        end_date: None,
                        max_teams: req.8,
                        fee: None,
                        is_public: req.9,
                        organizer_id,
                    })
                    .await
                    .map(|c| format!("« {} » créée", c.name))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        name.set(String::new());
                        code.set(String::new());
                        location.set(String::new());
                        max_teams.set(String::new());
                        is_public.set(true);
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
        location.set(String::new());
        max_teams.set(String::new());
        is_public.set(true);
    };

    rsx! {
        section { class: "page-card",
            h3 { "Compétitions — tournois & coupes ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Code",
                    input { class: "page-input w-full", value: "{code}", oninput: move |e| code.set(e.value()) }
                }
                Field { label: "Type",
                    select {
                        class: "page-input w-full",
                        value: "{competition_type}",
                        onchange: move |e| competition_type.set(e.value()),
                        for t in CompetitionType::ALL {
                            option { value: "{t.as_str()}", "{competition_type_label(t)}" }
                        }
                    }
                }
                Field { label: "Catégorie",
                    select {
                        class: "page-input w-full",
                        value: "{category}",
                        onchange: move |e| category.set(e.value()),
                        for c in CompetitionCategory::ALL {
                            option { value: "{c.as_str()}", "{competition_category_label(c)}" }
                        }
                    }
                }
                Field { label: "Matériau",
                    select {
                        class: "page-input w-full",
                        value: "{material}",
                        onchange: move |e| material.set(e.value()),
                        for m in CompetitionMaterial::ALL {
                            option { value: "{m.as_str()}", "{competition_material_label(m)}" }
                        }
                    }
                }
                Field { label: "Saison *",
                    input { class: "page-input w-full", value: "{season}", oninput: move |e| season.set(e.value()), required: true }
                }
                Field { label: "Format",
                    select {
                        class: "page-input w-full",
                        value: "{format}",
                        onchange: move |e| format.set(e.value()),
                        for f in CompetitionFormat::ALL {
                            option { value: "{f.as_str()}", "{competition_format_label(f)}" }
                        }
                    }
                }
                Field { label: "Lieu",
                    input { class: "page-input w-full", value: "{location}", oninput: move |e| location.set(e.value()) }
                }
                Field { label: "Équipes max",
                    input { class: "page-input w-full", r#type: "number", value: "{max_teams}", oninput: move |e| max_teams.set(e.value()) }
                }
                Field { label: "Publique",
                    input {
                        class: "page-input",
                        r#type: "checkbox",
                        checked: is_public(),
                        onchange: move |e| is_public.set(e.checked()),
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
                p { class: "page-empty", "Aucune compétition." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Type" } th { "Catégorie" } th { "Saison" } th { "Statut" } th { "Lieu" } th { "" } } }
                        tbody {
                            for c in items.clone() {
                                tr { key: "{c.id}",
                                    td { "{c.name}" }
                                    td { "{competition_type_label(&c.competition_type)}" }
                                    td { "{competition_category_label(&c.category)}" }
                                    td { "{c.season}" }
                                    td { "{competition_status_label(&c.status)}" }
                                    td { "{c.location.as_deref().unwrap_or(\"—\")}" }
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
                                                    competition_type.set(c.competition_type.as_str().to_string());
                                                    category.set(c.category.as_str().to_string());
                                                    material.set(c.material.as_str().to_string());
                                                    season.set(c.season.clone());
                                                    format.set(c.format.as_str().to_string());
                                                    location.set(c.location.clone().unwrap_or_default());
                                                    max_teams.set(c.max_teams.map(|m| m.to_string()).unwrap_or_default());
                                                    is_public.set(c.is_public);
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
                                                    if !confirm_delete("la compétition", &c.name) {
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
                                                        match api.admin_delete_competition(id).await {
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
