//! Panel super admin : CRUD des clubs (`/admin/clubs`).

use crate::components::admin::{confirm_delete, empty_to_none, parse_uuid_opt, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{Club, CreateClubRequest, Federation, UpdateClubRequest};
use uuid::Uuid;

/// Panel CRUD des clubs.
#[component]
pub fn ClubsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let clubs_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_clubs().await }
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
    let mut code = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut postal_code = use_signal(String::new);
    let mut league = use_signal(String::new);
    let mut division = use_signal(String::new);
    let mut federation_id = use_signal(String::new);
    let mut contact_email = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Club> = match &*clubs_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let federations: Vec<Federation> = match &*feds_res.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let Some(fed_id) = parse_uuid_opt(&federation_id()) else {
                feedback.set(Some((false, "Sélectionnez une fédération".to_string())));
                return;
            };
            if name().trim().is_empty() || code().trim().is_empty() || city().trim().is_empty() {
                feedback.set(Some((false, "Nom, code et ville sont requis".to_string())));
                return;
            }
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut code = code;
            let mut city = city;
            let mut postal_code = postal_code;
            let mut league = league;
            let mut division = division;
            let mut federation_id = federation_id;
            let mut contact_email = contact_email;
            let editing_id = editing();
            let req = (
                name(),
                code(),
                city(),
                postal_code(),
                league(),
                division(),
                contact_email(),
                fed_id,
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_club(
                        id,
                        &UpdateClubRequest {
                            name: Some(req.0),
                            nickname: None,
                            code: Some(req.1),
                            city: Some(req.2),
                            postal_code: empty_to_none(&req.3),
                            league: Some(req.4),
                            division: Some(req.5),
                            federation_id: Some(Some(req.7)),
                            contact_email: empty_to_none(&req.6),
                            contact_phone: None,
                            website: None,
                        },
                    )
                    .await
                    .map(|c| format!("« {} » mis à jour", c.name))
                } else {
                    api.admin_create_club(&CreateClubRequest {
                        name: req.0,
                        nickname: None,
                        code: req.1,
                        city: req.2,
                        postal_code: empty_to_none(&req.3),
                        league: req.4,
                        division: req.5,
                        federation_id: req.7,
                        contact_email: empty_to_none(&req.6),
                        contact_phone: None,
                        website: None,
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
                        city.set(String::new());
                        postal_code.set(String::new());
                        league.set(String::new());
                        division.set(String::new());
                        federation_id.set(String::new());
                        contact_email.set(String::new());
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
        city.set(String::new());
        postal_code.set(String::new());
        league.set(String::new());
        division.set(String::new());
        federation_id.set(String::new());
        contact_email.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Clubs ({items.len()})" }
            if federations.is_empty() {
                p { class: "page-error", "Créez d'abord une fédération (onglet Fédérations) avant de créer un club." }
            }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{name}", oninput: move |e| name.set(e.value()), required: true }
                }
                Field { label: "Code *",
                    input { class: "page-input w-full", value: "{code}", oninput: move |e| code.set(e.value()), required: true }
                }
                Field { label: "Ville *",
                    input { class: "page-input w-full", value: "{city}", oninput: move |e| city.set(e.value()), required: true }
                }
                Field { label: "Code postal",
                    input { class: "page-input w-full", value: "{postal_code}", oninput: move |e| postal_code.set(e.value()) }
                }
                Field { label: "Ligue",
                    input { class: "page-input w-full", value: "{league}", oninput: move |e| league.set(e.value()) }
                }
                Field { label: "Division",
                    input { class: "page-input w-full", value: "{division}", oninput: move |e| division.set(e.value()) }
                }
                Field { label: "Fédération *",
                    select {
                        class: "page-input w-full",
                        value: "{federation_id}",
                        onchange: move |e| federation_id.set(e.value()),
                        option { value: "", "— choisir —" }
                        for f in federations.clone() {
                            option { key: "{f.id}", value: "{f.id}", "{f.name}" }
                        }
                    }
                }
                Field { label: "Email de contact",
                    input { class: "page-input w-full", value: "{contact_email}", oninput: move |e| contact_email.set(e.value()) }
                }
                div { class: "md:col-span-4 flex gap-2",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::S,
                        disabled: busy() || federation_id().trim().is_empty(),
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
                p { class: "page-empty", "Aucun club." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Code" } th { "Ville" } th { "Ligue" } th { "Division" } th { "Statut" } th { "" } } }
                        tbody {
                            for c in items.clone() {
                                tr { key: "{c.id}",
                                    td { "{c.name}" }
                                    td { "{c.code}" }
                                    td { "{c.city}" }
                                    td { "{c.league}" }
                                    td { "{c.division}" }
                                    td { "{c.status.as_str()}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let c = c.clone();
                                                move |_| {
                                                    editing.set(Some(c.id));
                                                    name.set(c.name.clone());
                                                    code.set(c.code.clone());
                                                    city.set(c.city.clone());
                                                    postal_code.set(c.postal_code.clone().unwrap_or_default());
                                                    league.set(c.league.clone());
                                                    division.set(c.division.clone());
                                                    contact_email.set(c.contact_email.clone().unwrap_or_default());
                                                    federation_id.set(c.federation_id.map(|f| f.to_string()).unwrap_or_default());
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
                                                    if !confirm_delete("le club", &c.name) {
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
                                                        match api.admin_delete_club(id).await {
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
