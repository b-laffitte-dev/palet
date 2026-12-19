//! Panel super admin : CRUD des utilisateurs de tous les rôles
//! (`/admin/users`). Anti-verrouillage : on ne modifie ni ne supprime
//! jamais son propre compte (les contrôles sont désactivés côté UI et
//! refusés côté API avec un 403).

use crate::components::admin::{confirm_delete, empty_to_none, is_self_id, parse_uuid_opt, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant, ComboOption, Combobox};
use crate::services::api::ApiService;
use crate::utils::labels::{role_label, user_status_label};
use dioxus::prelude::*;
use palet_shared::{
    AdminCreateUserRequest, AdminUpdateUserRequest, Club, UserProfile, UserRole, UserStatus,
};
use uuid::Uuid;

/// Panel CRUD des comptes utilisateurs.
#[component]
pub fn UsersPanel(self_id: Option<Uuid>) -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.get_admin_users().await }
        }
    });
    let clubs_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_clubs().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut first_name = use_signal(String::new);
    let mut last_name = use_signal(String::new);
    let mut role = use_signal(|| "fan".to_string());
    let mut status = use_signal(|| "active".to_string());
    let mut club_id = use_signal(String::new);
    let mut license_number = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<UserProfile> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };
    let club_options: Vec<ComboOption> = match &*clubs_res.read() {
        Some(Ok(clubs)) => clubs
            .iter()
            .map(|c: &Club| ComboOption {
                value: c.id.to_string(),
                label: format!("{} ({} — {})", c.name, c.code, c.city),
            })
            .collect(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if email().trim().is_empty()
                || first_name().trim().is_empty()
                || last_name().trim().is_empty()
            {
                feedback.set(Some((
                    false,
                    "Email, prénom et nom sont requis".to_string(),
                )));
                return;
            }
            let editing_id = editing();
            if editing_id.is_none() && password().len() < 8 {
                feedback.set(Some((
                    false,
                    "Le mot de passe doit contenir au moins 8 caractères".to_string(),
                )));
                return;
            }
            if editing_id.is_some() && !password().is_empty() && password().len() < 8 {
                feedback.set(Some((
                    false,
                    "Le nouveau mot de passe doit contenir au moins 8 caractères".to_string(),
                )));
                return;
            }
            let role_parsed: UserRole = role().parse().unwrap_or(UserRole::Fan);
            let status_parsed: UserStatus = status().parse().unwrap_or(UserStatus::Active);
            // club_id : vide = aucun (création) / effacé (édition), uuid = posé.
            let club_opt = parse_uuid_opt(&club_id());
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut email = email;
            let mut password = password;
            let mut first_name = first_name;
            let mut last_name = last_name;
            let mut role = role;
            let mut status = status;
            let mut club_id = club_id;
            let mut license_number = license_number;
            let req = (
                email(),
                password(),
                first_name(),
                last_name(),
                role_parsed,
                status_parsed,
                club_opt,
                license_number(),
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_user(
                        id,
                        &AdminUpdateUserRequest {
                            email: Some(req.0),
                            password: if req.1.is_empty() { None } else { Some(req.1) },
                            first_name: Some(req.2),
                            last_name: Some(req.3),
                            role: Some(req.4),
                            // Édition : champ vide = effacer le rattachement
                            // (`Some(None)`), rempli = poser le club. Le backend
                            // force de toute façon club_id à NULL si le rôle
                            // effectif n'est pas club.
                            club_id: Some(req.6),
                            license_number: if req.7.trim().is_empty() {
                                None
                            } else {
                                Some(Some(req.7))
                            },
                            status: Some(req.5),
                        },
                    )
                    .await
                    .map(|u| format!("{} mis à jour", u.email))
                } else {
                    api.admin_create_user(&AdminCreateUserRequest {
                        email: req.0,
                        password: req.1,
                        first_name: req.2,
                        last_name: req.3,
                        role: req.4,
                        club_id: req.6,
                        license_number: empty_to_none(&req.7),
                        status: Some(req.5),
                    })
                    .await
                    .map(|u| format!("{} créé ({})", u.email, role_label(&u.role)))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        email.set(String::new());
                        password.set(String::new());
                        first_name.set(String::new());
                        last_name.set(String::new());
                        role.set("fan".to_string());
                        status.set("active".to_string());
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
        email.set(String::new());
        password.set(String::new());
        first_name.set(String::new());
        last_name.set(String::new());
        role.set("fan".to_string());
        status.set("active".to_string());
        club_id.set(String::new());
        license_number.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Utilisateurs ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-4 gap-3 mb-4", onsubmit: submit,
                Field { label: "Email *",
                    input { class: "page-input w-full", r#type: "email", value: "{email}", oninput: move |e| email.set(e.value()), required: true }
                }
                Field { label: if editing().is_some() { "Nouveau mot de passe (vide = inchangé)" } else { "Mot de passe * (8 caractères min)" },
                    input { class: "page-input w-full", r#type: "password", value: "{password}", oninput: move |e| password.set(e.value()), required: editing().is_none() }
                }
                Field { label: "Prénom *",
                    input { class: "page-input w-full", value: "{first_name}", oninput: move |e| first_name.set(e.value()), required: true }
                }
                Field { label: "Nom *",
                    input { class: "page-input w-full", value: "{last_name}", oninput: move |e| last_name.set(e.value()), required: true }
                }
                Field { label: "Rôle",
                    select {
                        class: "page-input w-full",
                        value: "{role}",
                        onchange: move |e| role.set(e.value()),
                        for r in UserRole::ALL {
                            option { value: "{r.as_str()}", "{role_label(&r)}" }
                        }
                    }
                }
                Field { label: "Statut",
                    select {
                        class: "page-input w-full",
                        value: "{status}",
                        onchange: move |e| status.set(e.value()),
                        for s in UserStatus::ALL {
                            option { value: "{s.as_str()}", "{user_status_label(&s)}" }
                        }
                    }
                }
                Field { label: "Club (rôle club uniquement)",
                    Combobox {
                        options: club_options.clone(),
                        value: "{club_id}",
                        on_change: move |v| club_id.set(v),
                        placeholder: "Rechercher un club…",
                        allow_empty: true,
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
                        if editing().is_some() { "Enregistrer" } else { "Créer le compte" }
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
                p { class: "page-empty", "Aucun utilisateur." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Utilisateur" } th { "Email" } th { "Rôle" } th { "Statut" } th { "Licence" } th { "" } } }
                        tbody {
                            for u in items.clone() {
                                tr { key: "{u.id}",
                                    td {
                                        "{u.first_name} {u.last_name}"
                                        if is_self_id(self_id, u.id) {
                                            span { class: "badge", " (vous)" }
                                        }
                                    }
                                    td { "{u.email}" }
                                    td { "{role_label(&u.role)}" }
                                    td { "{user_status_label(&u.status)}" }
                                    td { "{u.license_number.as_deref().unwrap_or(\"—\")}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            disabled: is_self_id(self_id, u.id),
                                            onclick: {
                                                let u = u.clone();
                                                move |_| {
                                                    editing.set(Some(u.id));
                                                    email.set(u.email.clone());
                                                    password.set(String::new());
                                                    first_name.set(u.first_name.clone());
                                                    last_name.set(u.last_name.clone());
                                                    role.set(u.role.as_str().to_string());
                                                    status.set(u.status.as_str().to_string());
                                                    club_id.set(u.club_id.map(|c| c.to_string()).unwrap_or_default());
                                                    license_number.set(u.license_number.clone().unwrap_or_default());
                                                }
                                            },
                                            if is_self_id(self_id, u.id) { "Protégé" } else { "Modifier" }
                                        }
                                        Button {
                                            variant: ButtonVariant::Danger,
                                            size: ButtonSize::S,
                                            disabled: busy() || is_self_id(self_id, u.id),
                                            onclick: {
                                                let api = api.clone();
                                                let u = u.clone();
                                                move |_| {
                                                    if !confirm_delete("le compte", &u.email) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = u.id;
                                                    let label = u.email.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_user(id).await {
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
