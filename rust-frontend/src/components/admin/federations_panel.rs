//! Panel super admin : CRUD des fédérations (`/admin/federations`).

use crate::components::admin::{confirm_delete, empty_to_none, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use dioxus::prelude::*;
use palet_shared::{CreateFederationRequest, Federation, UpdateFederationRequest};
use uuid::Uuid;

/// Panel CRUD des fédérations (FNSMR, commissions départementales…).
#[component]
pub fn FederationsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_federations().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut name = use_signal(String::new);
    let mut slug = use_signal(String::new);
    let mut description = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<Federation> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() {
                feedback.set(Some((false, "Le nom est requis".to_string())));
                return;
            }
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut name = name;
            let mut slug = slug;
            let mut description = description;
            let editing_id = editing();
            let req = (name(), slug(), description());
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_federation(
                        id,
                        &UpdateFederationRequest {
                            name: Some(req.0),
                            slug: empty_to_none(&req.1),
                            description: empty_to_none(&req.2),
                        },
                    )
                    .await
                    .map(|f| format!("« {} » mise à jour", f.name))
                } else {
                    api.admin_create_federation(&CreateFederationRequest {
                        name: req.0,
                        slug: req.1,
                        description: empty_to_none(&req.2),
                    })
                    .await
                    .map(|f| format!("« {} » créée (slug « {} » ▪)", f.name, f.slug))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        name.set(String::new());
                        slug.set(String::new());
                        description.set(String::new());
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
        slug.set(String::new());
        description.set(String::new());
    };

    rsx! {
        section { class: "page-card",
            h3 { "Fédérations ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-3 gap-3 mb-4", onsubmit: submit,
                Field { label: "Nom *",
                    input {
                        class: "page-input w-full",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                        required: true,
                    }
                }
                Field { label: "Slug (vide = dérivé du nom)",
                    input {
                        class: "page-input w-full",
                        value: "{slug}",
                        oninput: move |e| slug.set(e.value()),
                    }
                }
                Field { label: "Description",
                    input {
                        class: "page-input w-full",
                        value: "{description}",
                        oninput: move |e| description.set(e.value()),
                    }
                }
                div { class: "md:col-span-3 flex gap-2",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::S,
                        disabled: busy() || name().trim().is_empty(),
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
                p { class: "page-empty", "Aucune fédération." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead {
                            tr { th { "Nom" } th { "Slug" } th { "Description" } th { "" } }
                        }
                        tbody {
                            for f in items.clone() {
                                tr { key: "{f.id}",
                                    td { "{f.name}" }
                                    td { "{f.slug}" }
                                    td { "{f.description.as_deref().unwrap_or(\"—\")}" }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let f = f.clone();
                                                move |_| {
                                                    editing.set(Some(f.id));
                                                    name.set(f.name.clone());
                                                    slug.set(f.slug.clone());
                                                    description.set(f.description.clone().unwrap_or_default());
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
                                                let f = f.clone();
                                                move |_| {
                                                    if !confirm_delete("la fédération", &f.name) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = f.id;
                                                    let name_f = f.name.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_federation(id).await {
                                                            Ok(_) => feedback.set(Some((true, format!("« {name_f} » supprimée")))),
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
