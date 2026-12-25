//! Panel super admin : CRUD des fédérations (`/admin/federations`).

use crate::components::admin::{spawn_action, Feedback, Field, RowActions};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::components::layout::read_list;
use crate::services::api::ApiService;
use crate::utils::forms::{confirm_delete, empty_to_none};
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

    let items: Vec<Federation> = read_list(&resource.read());

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if name().trim().is_empty() {
                feedback.set(Some((false, "Le nom est requis".to_string())));
                return;
            }
            let api = api.clone();
            let editing_id = editing();
            let req = (name(), slug(), description());
            spawn_action(
                busy,
                feedback,
                version,
                async move {
                    feedback.set(None);
                    if let Some(id) = editing_id {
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
                    }
                },
                move || {
                    editing.set(None);
                    name.set(String::new());
                    slug.set(String::new());
                    description.set(String::new());
                },
            );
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

            Feedback { feedback: feedback() }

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
                                    RowActions {
                                        on_edit: {
                                            let f = f.clone();
                                            move |_| {
                                                editing.set(Some(f.id));
                                                name.set(f.name.clone());
                                                slug.set(f.slug.clone());
                                                description.set(f.description.clone().unwrap_or_default());
                                            }
                                        },
                                        on_delete: {
                                            let api = api.clone();
                                            let f = f.clone();
                                            move |_| {
                                                if !confirm_delete("la fédération", &f.name) {
                                                    return;
                                                }
                                                let api = api.clone();
                                                let id = f.id;
                                                let label = f.name.clone();
                                                spawn_action(
                                                    busy,
                                                    feedback,
                                                    version,
                                                    async move {
                                                        api.admin_delete_federation(id)
                                                            .await
                                                            .map(|_| format!("« {label} » supprimée"))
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
