//! Administration RBAC — réservée au super admin (garde de route `/admin`) :
//! liste des comptes, changement de rôle et de statut (via `/admin/users`).

use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::Layout;
use crate::hooks::use_auth::use_auth;
use crate::services::api::ApiService;
use crate::utils::labels::{is_super_admin, role_label, user_status_label};
use dioxus::prelude::*;
use palet_shared::{UserProfile, UserRole, UserStatus};
use uuid::Uuid;

/// Page d'administration des utilisateurs (super admin uniquement).
#[component]
pub fn Admin() -> Element {
    let api = ApiService::new();
    let auth = use_auth();
    let user = auth.read().user.clone();
    let allowed = user.as_ref().is_some_and(|u| is_super_admin(&u.role));
    let self_id = user.as_ref().map(|u| u.id);

    let mut version = use_signal(|| 0u32);
    let users = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.get_admin_users().await }
        }
    });

    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let users_list: Vec<UserProfile> = match &*users.read() {
        Some(Ok(u)) => u.clone(),
        _ => Vec::new(),
    };

    if !allowed {
        return rsx! {
            Layout {
                main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                    div { class: "max-w-7xl mx-auto",
                        h1 { class: "page-title", "Administration" }
                        if user.is_none() {
                            p { class: "page-sub", "Vous devez être connecté avec un compte super admin." }
                            Link { to: "/connexion", class: "badge", "Se connecter" }
                        } else {
                            p { class: "page-sub", "Cet espace est réservé au super admin (gestion des rôles et des comptes)." }
                        }
                    }
                }
            }
        };
    }

    let change_role = {
        let api = api.clone();
        move |target: Uuid, role: UserRole| {
            let api = api.clone();
            busy.set(true);
            feedback.set(None);
            spawn(async move {
                let result = api
                    .set_user_role(target, role)
                    .await
                    .map(|u| format!("{} est désormais {}", u.email, role_label(&u.role)));
                match result {
                    Ok(msg) => feedback.set(Some((true, msg))),
                    Err(e) => feedback.set(Some((false, e))),
                }
                version.set(version() + 1);
                busy.set(false);
            });
        }
    };
    let change_status = {
        let api = api.clone();
        move |target: Uuid, status: UserStatus| {
            let api = api.clone();
            busy.set(true);
            feedback.set(None);
            spawn(async move {
                let result = api
                    .set_user_status(target, status)
                    .await
                    .map(|u| format!("{} : statut {}", u.email, user_status_label(&u.status)));
                match result {
                    Ok(msg) => feedback.set(Some((true, msg))),
                    Err(e) => feedback.set(Some((false, e))),
                }
                version.set(version() + 1);
                busy.set(false);
            });
        }
    };
    let rc_role = change_role.clone();
    let rc_status = change_status.clone();

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "max-w-7xl mx-auto",
                    h1 { class: "page-title", "Administration" }
                    p { class: "page-sub",
                        "Gestion RBAC des comptes : rôles (Fan → Joueur → Club → Fédération → Super admin) et statuts. Hiérarchie totale, {users_list.len()} compte(s)."
                    }
                    section { class: "page-card",
                        h3 { "Utilisateurs ({users_list.len()})" }
                        if users.read().is_some() && users_list.is_empty() {
                            p { class: "page-empty", "Chargement ou aucun utilisateur…" }
                        } else if users_list.is_empty() {
                            p { class: "page-empty", "Aucun utilisateur." }
                        } else {
                            div { class: "table-wrap",
                                table { class: "table",
                                    thead {
                                        tr {
                                            th { "Utilisateur" } th { "Email" } th { "Rôle" } th { "Statut" } th { "" }
                                        }
                                    }
                                    tbody {
                                        for u in &users_list {
                                            tr { key: "{u.id}",
                                                td {
                                                    "{u.first_name} {u.last_name}"
                                                    if Some(u.id) == self_id {
                                                        span { class: "badge", " (vous)" }
                                                    }
                                                }
                                                td { "{u.email}" }
                                                td {
                                                    select {
                                                        class: "page-input",
                                                        disabled: busy() || Some(u.id) == self_id,
                                                        onchange: {
                                                            let mut rc = rc_role.clone();
                                                            let id = u.id;
                                                            move |evt: FormEvent| {
                                                                if let Ok(role) = evt.value().parse::<UserRole>() {
                                                                    rc(id, role);
                                                                }
                                                            }
                                                        },
                                                        for role in UserRole::ALL {
                                                            if u.role == role {
                                                                option { value: "{role.as_str()}", selected: true, "{role_label(&role)}" }
                                                            } else {
                                                                option { value: "{role.as_str()}", "{role_label(&role)}" }
                                                            }
                                                        }
                                                    }
                                                }
                                                td {
                                                    select {
                                                        class: "page-input",
                                                        disabled: busy() || Some(u.id) == self_id,
                                                        onchange: {
                                                            let mut rc = rc_status.clone();
                                                            let id = u.id;
                                                            move |evt: FormEvent| {
                                                                if let Ok(status) = evt.value().parse::<UserStatus>() {
                                                                    rc(id, status);
                                                                }
                                                            }
                                                        },
                                                        for status in UserStatus::ALL {
                                                            if u.status == status {
                                                                option { value: "{status.as_str()}", selected: true, "{user_status_label(&status)}" }
                                                            } else {
                                                                option { value: "{status.as_str()}", "{user_status_label(&status)}" }
                                                            }
                                                        }
                                                    }
                                                }
                                                td {
                                                    if Some(u.id) == self_id {
                                                        Button {
                                                            variant: ButtonVariant::Ghost,
                                                            size: ButtonSize::S,
                                                            disabled: true,
                                                            "Protégé"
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
                    if let Some((ok, msg)) = &*feedback.read() {
                        if *ok {
                            p { class: "page-sub", "{msg}" }
                        } else {
                            p { class: "page-error", "{msg}" }
                        }
                    }
                }
            }
        }
    }
}
