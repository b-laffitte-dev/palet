//! Panel super admin : CRUD des matchs (`/admin/matchs`).

use crate::components::admin::{
    confirm_delete, datetime_local_to_rfc3339, empty_to_none, parse_uuid_opt, Field,
};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use crate::utils::labels::match_status_label;
use dioxus::prelude::*;
use palet_shared::{
    CompetitionEvent, CompetitionType, CreateMatchRequest, Match, MatchStatus, MatchWinner, Team,
    UpdateMatchRequest,
};
use time::OffsetDateTime;
use uuid::Uuid;

/// Panel CRUD des matchs (création avec équipes/compédure, édition des
/// scores, statut, vainqueur et vérification).
#[component]
pub fn MatchsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let matchs_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_matches().await }
        }
    });
    let comps_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_competitions().await }
        }
    });
    let teams_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_teams().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut competition_id = use_signal(String::new);
    let mut competition_type = use_signal(|| "tournament".to_string());
    let mut team1_id = use_signal(String::new);
    let mut team2_id = use_signal(String::new);
    let mut date = use_signal(String::new);
    let mut location = use_signal(String::new);
    let mut score1 = use_signal(String::new);
    let mut score2 = use_signal(String::new);
    let mut status = use_signal(|| "scheduled".to_string());
    let mut winner = use_signal(|| "team1".to_string());
    let mut verified = use_signal(|| false);
    let busy = use_signal(|| false);
    let feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Match> = match &*matchs_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let comps: Vec<CompetitionEvent> = match &*comps_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let teams: Vec<Team> = match &*teams_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let statuses: Vec<MatchStatus> = MatchStatus::ALL_STR
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    let team_names: std::collections::HashMap<Uuid, String> =
        teams.iter().map(|t| (t.id, t.name.clone())).collect();
    let team_name = move |id: Uuid| -> String {
        team_names
            .get(&id)
            .cloned()
            .unwrap_or_else(|| id.to_string())
    };

    let submit = {
        let api = api.clone();
        let team_name = team_name.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let editing_id = editing();
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut competition_id = competition_id;
            let competition_type = competition_type;
            let mut team1_id = team1_id;
            let mut team2_id = team2_id;
            let mut date = date;
            let mut location = location;
            let mut score1 = score1;
            let mut score2 = score2;
            let mut status = status;
            let winner = winner;
            let mut verified = verified;
            let team_name = team_name.clone();
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_match(
                        id,
                        &UpdateMatchRequest {
                            team1_score: score1().trim().parse().ok(),
                            team2_score: score2().trim().parse().ok(),
                            status: status().parse().ok(),
                            winner: Some(winner().parse().unwrap_or(MatchWinner::Team1)),
                            verified: Some(verified()),
                        },
                    )
                    .await
                    .map(|m| format!("Match {} mis à jour", m.id))
                } else {
                    let (Some(comp), Some(t1), Some(t2)) = (
                        parse_uuid_opt(&competition_id()),
                        parse_uuid_opt(&team1_id()),
                        parse_uuid_opt(&team2_id()),
                    ) else {
                        feedback.set(Some((
                            false,
                            "Compétition, équipe 1 et équipe 2 sont requises".to_string(),
                        )));
                        busy.set(false);
                        return;
                    };
                    let parsed_date = OffsetDateTime::parse(
                        &datetime_local_to_rfc3339(&date()),
                        &time::macros::format_description!(
                            "[year]-[month]-[day]T[hour]:[minute]:[second]Z"
                        ),
                    );
                    let Some(date) = parsed_date.ok() else {
                        feedback.set(Some((false, "Date invalide".to_string())));
                        busy.set(false);
                        return;
                    };
                    api.admin_create_match(&CreateMatchRequest {
                        competition_id: comp,
                        competition_type: competition_type()
                            .parse()
                            .unwrap_or(CompetitionType::Tournament),
                        team1_id: t1,
                        team2_id: t2,
                        date,
                        location: empty_to_none(&location()),
                        journee: None,
                        phase: None,
                        round: None,
                        best_of: Some(13),
                    })
                    .await
                    .map(|m| {
                        format!(
                            "Match {} créé ({} vs {})",
                            m.id,
                            team_name(t1),
                            team_name(t2)
                        )
                    })
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        competition_id.set(String::new());
                        team1_id.set(String::new());
                        team2_id.set(String::new());
                        date.set(String::new());
                        location.set(String::new());
                        score1.set(String::new());
                        score2.set(String::new());
                        status.set("scheduled".to_string());
                        verified.set(false);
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
        score1.set(String::new());
        score2.set(String::new());
        status.set("scheduled".to_string());
        verified.set(false);
    };

    rsx! {
        section { class: "page-card",
            h3 { "Matchs ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                if editing().is_none() {
                    Field { label: "Compétition *",
                        select {
                            class: "page-input w-full",
                            value: "{competition_id}",
                            onchange: move |e| competition_id.set(e.value()),
                            option { value: "", "— choisir —" }
                            for c in comps.clone() {
                                option { key: "{c.id}", value: "{c.id}", "{c.name}" }
                            }
                        }
                    }
                    Field { label: "Type",
                        select {
                            class: "page-input w-full",
                            value: "{competition_type}",
                            onchange: move |e| competition_type.set(e.value()),
                            for t in CompetitionType::ALL {
                                option { value: "{t.as_str()}", "{t.as_str()}" }
                            }
                        }
                    }
                    Field { label: "Équipe 1 *",
                        select {
                            class: "page-input w-full",
                            value: "{team1_id}",
                            onchange: move |e| team1_id.set(e.value()),
                            option { value: "", "— choisir —" }
                            for t in teams.clone() {
                                option { key: "{t.id}", value: "{t.id}", "{t.name}" }
                            }
                        }
                    }
                    Field { label: "Équipe 2 *",
                        select {
                            class: "page-input w-full",
                            value: "{team2_id}",
                            onchange: move |e| team2_id.set(e.value()),
                            option { value: "", "— choisir —" }
                            for t in teams.clone() {
                                option { key: "{t.id}", value: "{t.id}", "{t.name}" }
                            }
                        }
                    }
                    Field { label: "Date *",
                        input { class: "page-input w-full", r#type: "datetime-local", value: "{date}", oninput: move |e| date.set(e.value()), required: true }
                    }
                    Field { label: "Lieu",
                        input { class: "page-input w-full", value: "{location}", oninput: move |e| location.set(e.value()) }
                    }
                }
                Field { label: "Score équipe 1",
                    input { class: "page-input w-full", r#type: "number", value: "{score1}", oninput: move |e| score1.set(e.value()) }
                }
                Field { label: "Score équipe 2",
                    input { class: "page-input w-full", r#type: "number", value: "{score2}", oninput: move |e| score2.set(e.value()) }
                }
                Field { label: "Statut",
                    select {
                        class: "page-input w-full",
                        value: "{status}",
                        onchange: move |e| status.set(e.value()),
                        for s in statuses.clone() {
                            option { value: "{s.as_str()}", "{match_status_label(&s)}" }
                        }
                    }
                }
                Field { label: "Vainqueur",
                    select {
                        class: "page-input w-full",
                        value: "{winner}",
                        onchange: move |e| winner.set(e.value()),
                        for w in MatchWinner::ALL {
                            option { value: "{w.as_str()}", "{w.as_str()}" }
                        }
                    }
                }
                Field { label: "Vérifié",
                    input {
                        class: "page-input",
                        r#type: "checkbox",
                        checked: verified(),
                        onchange: move |e| verified.set(e.checked()),
                    }
                }
                div { class: "md:col-span-4 flex gap-2",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::S,
                        disabled: busy(),
                        r#type: "submit".to_string(),
                        if editing().is_some() { "Enregistrer" } else { "Créer le match" }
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
                p { class: "page-empty", "Aucun match." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Match" } th { "Score" } th { "Statut" } th { "Vérifié" } th { "" } } }
                        tbody {
                            for m in items.clone() {
                                tr { key: "{m.id}",
                                    td { "{team_name(m.team1_id)} vs {team_name(m.team2_id)}" }
                                    td {
                                        "{m.team1_score.map(|s| s.to_string()).unwrap_or_else(|| \"-\".into())} - {m.team2_score.map(|s| s.to_string()).unwrap_or_else(|| \"-\".into())}"
                                    }
                                    td { "{match_status_label(&m.status)}" }
                                    td { if m.verified { "oui" } else { "non" } }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let m = m.clone();
                                                move |_| {
                                                    editing.set(Some(m.id));
                                                    score1.set(m.team1_score.map(|s| s.to_string()).unwrap_or_default());
                                                    score2.set(m.team2_score.map(|s| s.to_string()).unwrap_or_default());
                                                    status.set(m.status.as_str().to_string());
                                                    winner.set(m.winner.as_ref().map(|w| w.as_str().to_string()).unwrap_or_else(|| "team1".to_string()));
                                                    verified.set(m.verified);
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
                                                let m = m.clone();
                                                let team_name = team_name.clone();
                                                move |_| {
                                                    if !confirm_delete("le match", &format!("{} vs {}", team_name(m.team1_id), team_name(m.team2_id))) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = m.id;
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_match(id).await {
                                                            Ok(_) => feedback.set(Some((true, "Match supprimé".to_string()))),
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
