//! Panel super admin : CRUD des équipes (`/admin/equipes`).

use crate::components::admin::{confirm_delete, parse_uuid_opt, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant, ComboOption, Combobox};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{Club, CreateTeamRequest, Team, TeamStatus, UpdateTeamRequest};
use uuid::Uuid;

/// Panel CRUD des équipes.
#[component]
pub fn TeamsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let teams_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_teams().await }
        }
    });
    let clubs_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_clubs().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut club_id = use_signal(String::new);
    let mut captain_id = use_signal(String::new);
    let mut status = use_signal(|| "active".to_string());
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Team> = match &*teams_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let clubs: Vec<Club> = match &*clubs_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let club_name = |id: Uuid| -> String {
        clubs
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let club_options: Vec<ComboOption> = clubs
        .iter()
        .map(|c| ComboOption {
            value: c.id.to_string(),
            label: format!("{} ({} — {})", c.name, c.code, c.city),
        })
        .collect();

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let Some(club) = parse_uuid_opt(&club_id()) else {
                feedback.set(Some((false, "Sélectionnez un club".to_string())));
                return;
            };
            if name().trim().is_empty() {
                feedback.set(Some((false, "Le nom est requis".to_string())));
                return;
            }
            let status_parsed: TeamStatus = status().parse().unwrap_or(TeamStatus::Active);
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut club_id = club_id;
            let mut captain_id = captain_id;
            let mut status = status;
            let editing_id = editing();
            let req = (name(), club, parse_uuid_opt(&captain_id()), status_parsed);
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_team(
                        id,
                        &UpdateTeamRequest {
                            name: Some(req.0),
                            captain_id: req.2,
                            status: Some(req.3),
                        },
                    )
                    .await
                    .map(|t| format!("« {} » mise à jour", t.name))
                } else {
                    api.admin_create_team(&CreateTeamRequest {
                        name: req.0,
                        club_id: req.1,
                        captain_id: req.2,
                    })
                    .await
                    .map(|t| format!("« {} » créée", t.name))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        name.set(String::new());
                        club_id.set(String::new());
                        captain_id.set(String::new());
                        status.set("active".to_string());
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
        club_id.set(String::new());
        captain_id.set(String::new());
        status.set("active".to_string());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Équipes ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Club *",
                    Combobox {
                        options: club_options.clone(),
                        value: "{club_id}",
                        on_change: move |v| club_id.set(v),
                        placeholder: "Rechercher un club…",
                    }
                }
                Field { label: "Capitaine (UUID, optionnel)",
                    input { class: "page-input w-full", value: "{captain_id}", oninput: move |e| captain_id.set(e.value()) }
                }
                Field { label: "Statut",
                    select {
                        class: "page-input w-full",
                        value: "{status}",
                        onchange: move |e| status.set(e.value()),
                        for s in TeamStatus::ALL {
                            option { value: "{s.as_str()}", "{s.as_str()}" }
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
                p { class: "page-empty", "Aucune équipe." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Club" } th { "Victoires" } th { "Statut" } th { "" } } }
                        tbody {
                            for t in items.clone() {
                                tr { key: "{t.id}",
                                    td { "{t.name}" }
                                    td { "{club_name(t.club_id)}" }
                                    td { "{t.stats.wins} / {t.stats.matches}" }
                                    td { "{t.status.as_str()}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let t = t.clone();
                                                move |_| {
                                                    editing.set(Some(t.id));
                                                    name.set(t.name.clone());
                                                    club_id.set(t.club_id.to_string());
                                                    captain_id.set(t.captain_id.map(|c| c.to_string()).unwrap_or_default());
                                                    status.set(t.status.as_str().to_string());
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
                                                let t = t.clone();
                                                move |_| {
                                                    if !confirm_delete("l'équipe", &t.name) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = t.id;
                                                    let label = t.name.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_team(id).await {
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
