//! Panel super admin : CRUD des joueurs (`/admin/joueurs`).

use crate::components::admin::{confirm_delete, empty_to_none, parse_uuid_opt, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant, ComboOption, Combobox};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{Club, CreatePlayerRequest, DominantHand, Player};
use time::OffsetDateTime;
use uuid::Uuid;

/// Convertit une date `YYYY-MM-DD` (input date) en RFC 3339 minuit UTC.
fn date_to_rfc3339(s: &str) -> Option<OffsetDateTime> {
    let t = s.trim();
    if t.len() != 10 {
        return None;
    }
    OffsetDateTime::parse(
        &format!("{t}T00:00:00Z"),
        &time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]Z"),
    )
    .ok()
}

/// Panel CRUD des joueurs (licenciés rattachés à un club).
#[component]
pub fn PlayersPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let players_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_players().await }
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
    let mut first_name = use_signal(String::new);
    let mut last_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut birth_date = use_signal(String::new);
    let mut nationality = use_signal(|| "Française".to_string());
    let mut dominant_hand = use_signal(|| "right".to_string());
    let mut category = use_signal(|| "senior".to_string());
    let mut club_id = use_signal(String::new);
    let mut license_number = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Player> = match &*players_res.read() {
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
            let Some(birth) = date_to_rfc3339(&birth_date()) else {
                feedback.set(Some((
                    false,
                    "Date de naissance invalide (AAAA-MM-JJ)".to_string(),
                )));
                return;
            };
            if first_name().trim().is_empty()
                || last_name().trim().is_empty()
                || email().trim().is_empty()
            {
                feedback.set(Some((
                    false,
                    "Prénom, nom et email sont requis".to_string(),
                )));
                return;
            }
            let hand: DominantHand = dominant_hand().parse().unwrap_or(DominantHand::Right);
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let editing_id = editing();
            let req = (
                first_name(),
                last_name(),
                email(),
                birth,
                nationality(),
                hand,
                category(),
                club,
                license_number(),
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let build = |req: &(
                    String,
                    String,
                    String,
                    OffsetDateTime,
                    String,
                    DominantHand,
                    String,
                    Uuid,
                    String,
                )| CreatePlayerRequest {
                    first_name: req.0.clone(),
                    last_name: req.1.clone(),
                    email: req.2.clone(),
                    birth_date: req.3,
                    nationality: req.4.clone(),
                    dominant_hand: req.5.clone(),
                    category: req.6.clone(),
                    club_id: req.7,
                    license_number: empty_to_none(&req.8),
                    license_date: None,
                };
                let result = if let Some(id) = editing_id {
                    api.admin_update_player(id, &build(&req))
                        .await
                        .map(|p| format!("{} {} mis à jour", p.first_name, p.last_name))
                } else {
                    api.admin_create_player(&build(&req))
                        .await
                        .map(|p| format!("{} {} créé", p.first_name, p.last_name))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        first_name.set(String::new());
                        last_name.set(String::new());
                        email.set(String::new());
                        birth_date.set(String::new());
                        club_id.set(String::new());
                        license_number.set(String::new());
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
        first_name.set(String::new());
        last_name.set(String::new());
        email.set(String::new());
        birth_date.set(String::new());
        club_id.set(String::new());
        license_number.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Joueurs ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Prénom *",
                    input { class: "page-input w-full", value: "{first_name}", oninput: move |e| first_name.set(e.value()), required: true }
                }
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{last_name}", oninput: move |e| last_name.set(e.value()), required: true }
                }
                Field { label: "Email *",
                    input { class: "page-input w-full", r#type: "email", value: "{email}", oninput: move |e| email.set(e.value()), required: true }
                }
                Field { label: "Naissance * (AAAA-MM-JJ)",
                    input { class: "page-input w-full", r#type: "date", value: "{birth_date}", oninput: move |e| birth_date.set(e.value()), required: true }
                }
                Field { label: "Nationalité",
                    input { class: "page-input w-full", value: "{nationality}", oninput: move |e| nationality.set(e.value()) }
                }
                Field { label: "Main dominante",
                    select {
                        class: "page-input w-full",
                        value: "{dominant_hand}",
                        onchange: move |e| dominant_hand.set(e.value()),
                        for h in DominantHand::ALL {
                            option { value: "{h.as_str()}", "{h.as_str()}" }
                        }
                    }
                }
                Field { label: "Catégorie",
                    input { class: "page-input w-full", value: "{category}", oninput: move |e| category.set(e.value()) }
                }
                Field { label: "Club *",
                    Combobox {
                        options: club_options.clone(),
                        value: "{club_id}",
                        on_change: move |v| club_id.set(v),
                        placeholder: "Rechercher un club…",
                    }
                }
                Field { label: "Numéro de licence",
                    input { class: "page-input w-full", value: "{license_number}", oninput: move |e| license_number.set(e.value()) }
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
                p { class: "page-empty", "Aucun joueur." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Joueur" } th { "Email" } th { "Club" } th { "Licence" } th { "Statut" } th { "" } } }
                        tbody {
                            for p in items.clone() {
                                tr { key: "{p.id}",
                                    td { "{p.full_name}" }
                                    td { "{p.email}" }
                                    td { "{club_name(p.club_id)}" }
                                    td { "{p.license_number}" }
                                    td { "{p.status.as_str()}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let p = p.clone();
                                                move |_| {
                                                    editing.set(Some(p.id));
                                                    first_name.set(p.first_name.clone());
                                                    last_name.set(p.last_name.clone());
                                                    email.set(p.email.clone());
                                                    birth_date.set(p.birth_date.format(&time::macros::format_description!("[year]-[month]-[day]")).unwrap_or_default());
                                                    nationality.set(p.nationality.clone());
                                                    dominant_hand.set(p.dominant_hand.as_str().to_string());
                                                    category.set(p.category.clone());
                                                    club_id.set(p.club_id.to_string());
                                                    license_number.set(p.license_number.clone());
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
                                                let p = p.clone();
                                                move |_| {
                                                    if !confirm_delete("le joueur", &p.full_name) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = p.id;
                                                    let label = p.full_name.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_player(id).await {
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
