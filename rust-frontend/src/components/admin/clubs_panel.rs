//! Panel super admin : CRUD des clubs (`/admin/clubs`).
//!
//! Depuis la migration 0016, un club peut être affecté à plusieurs divisions
//! (table jonction `club_divisions`). Le formulaire utilise une liste de
//! cases à cocher pour sélectionner les divisions.

use crate::components::admin::{spawn_action, Feedback, Field, RowActions};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::read_list;
use crate::services::api::ApiService;
use crate::utils::forms::{confirm_delete, empty_to_none, parse_uuid_opt};
use crate::utils::labels::divisions_label;
use crate::utils::leagues::{league_name, league_name_map};
use dioxus::prelude::*;
use palet_shared::{Club, CreateClubRequest, Division, Federation, League, UpdateClubRequest};
use std::collections::HashSet;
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
    let divisions_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.admin_list_divisions().await }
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
    let mut city = use_signal(String::new);
    let mut postal_code = use_signal(String::new);
    let mut league_id = use_signal(String::new);
    let mut selected_divisions = use_signal(HashSet::<Uuid>::new);
    let mut federation_id = use_signal(String::new);
    let mut contact_email = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Club> = read_list(&clubs_res.read());
    let federations: Vec<Federation> = read_list(&feds_res.read());
    let divisions: Vec<Division> = read_list(&divisions_res.read());
    let leagues: Vec<League> = read_list(&leagues_res.read());
    let league_names = league_name_map(&leagues);

    let mut toggle_division = move |div_id: Uuid| {
        let mut current = selected_divisions();
        if current.contains(&div_id) {
            current.remove(&div_id);
        } else {
            current.insert(div_id);
        }
        selected_divisions.set(current);
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            let Some(fed_id) = parse_uuid_opt(&federation_id()) else {
                feedback.set(Some((false, "Sélectionnez une fédération".to_string())));
                return;
            };
            let Some(league_uuid) = parse_uuid_opt(&league_id()) else {
                feedback.set(Some((false, "Sélectionnez une ligue".to_string())));
                return;
            };
            if name().trim().is_empty() || code().trim().is_empty() || city().trim().is_empty() {
                feedback.set(Some((false, "Nom, code et ville sont requis".to_string())));
                return;
            }
            let api = api.clone();
            let editing_id = editing();
            let division_ids: Vec<Uuid> = selected_divisions().iter().copied().collect();
            let req = (
                name(),
                code(),
                city(),
                postal_code(),
                league_uuid,
                division_ids,
                contact_email(),
                fed_id,
            );
            spawn_action(
                busy,
                feedback,
                version,
                async move {
                    feedback.set(None);
                    if let Some(id) = editing_id {
                        api.admin_update_club(
                            id,
                            &UpdateClubRequest {
                                name: Some(req.0),
                                nickname: None,
                                code: Some(req.1),
                                city: Some(req.2),
                                postal_code: empty_to_none(&req.3),
                                league_id: Some(req.4),
                                division_ids: Some(req.5),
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
                            league_id: req.4,
                            division_ids: req.5,
                            federation_id: req.7,
                            contact_email: empty_to_none(&req.6),
                            contact_phone: None,
                            website: None,
                        })
                        .await
                        .map(|c| format!("« {} » créé", c.name))
                    }
                },
                move || {
                    editing.set(None);
                    name.set(String::new());
                    code.set(String::new());
                    city.set(String::new());
                    postal_code.set(String::new());
                    league_id.set(String::new());
                    selected_divisions.set(HashSet::new());
                    federation_id.set(String::new());
                    contact_email.set(String::new());
                },
            );
        }
    };

    let cancel_edit = move |_| {
        editing.set(None);
        name.set(String::new());
        code.set(String::new());
        city.set(String::new());
        postal_code.set(String::new());
        league_id.set(String::new());
        selected_divisions.set(HashSet::new());
        federation_id.set(String::new());
        contact_email.set(String::new());
    };

    let format_divisions = |club: &Club| -> String {
        if club.divisions.is_empty() {
            "—".to_string()
        } else {
            divisions_label(&club.divisions)
        }
    };

    rsx! {
        section { class: "page-card",
            h3 { "Clubs ({items.len()})" }
            if federations.is_empty() {
                p { class: "page-error", "Créez d'abord une fédération (onglet Fédérations) avant de créer un club." }
            }
            if leagues.is_empty() {
                p { class: "page-error", "Créez d'abord une ligue (onglet Ligues) avant de créer un club." }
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
                div { class: "md:col-span-4",
                    label { class: "block text-sm font-medium mb-1", "Divisions (une équipe par division)" }
                    if divisions.is_empty() {
                        p { class: "page-empty", "Créez d'abord des divisions (onglet Divisions)." }
                    } else {
                        div { class: "flex flex-wrap gap-3",
                            for d in divisions.clone() {
                                label { key: "{d.id}", class: "flex items-center gap-1 cursor-pointer",
                                    input {
                                        r#type: "checkbox",
                                        checked: selected_divisions().contains(&d.id),
                                        onchange: move |_| toggle_division(d.id),
                                    }
                                    "{d.name} ({league_name(&league_names, &d.league_id)} {d.season})"
                                }
                            }
                        }
                    }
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

            Feedback { feedback: feedback() }

            if items.is_empty() {
                p { class: "page-empty", "Aucun club." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Nom" } th { "Code" } th { "Ville" } th { "Ligue" } th { "Divisions" } th { "Statut" } th { "" } } }
                        tbody {
                            for c in items.clone() {
                                tr { key: "{c.id}",
                                    td { "{c.name}" }
                                    td { "{c.code}" }
                                    td { "{c.city}" }
                                    td { "{league_name(&league_names, &c.league_id)}" }
                                    td { "{format_divisions(&c)}" }
                                    td { "{c.status.as_str()}" }
                                    RowActions {
                                        on_edit: {
                                            let c = c.clone();
                                            move |_| {
                                                editing.set(Some(c.id));
                                                name.set(c.name.clone());
                                                code.set(c.code.clone());
                                                city.set(c.city.clone());
                                                postal_code.set(c.postal_code.clone().unwrap_or_default());
                                                league_id.set(c.league_id.to_string());
                                                selected_divisions.set(
                                                    c.divisions.iter().map(|d| d.id).collect()
                                                );
                                                contact_email.set(c.contact_email.clone().unwrap_or_default());
                                                federation_id.set(c.federation_id.map(|f| f.to_string()).unwrap_or_default());
                                            }
                                        },
                                        on_delete: {
                                            let api = api.clone();
                                            let c = c.clone();
                                            move |_| {
                                                if !confirm_delete("le club", &c.name) {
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
                                                        api.admin_delete_club(id)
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
