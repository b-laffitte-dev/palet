//! Panel super admin : CRUD des actualités (`/admin/actualites`).

use crate::components::admin::{confirm_delete, empty_to_none, Field};
use crate::components::common::{Button, ButtonSize, ButtonVariant};
use crate::services::api::ApiService;
use crate::utils::labels::news_category_label;
use dioxus::prelude::*;
use palet_shared::{CreateNewsRequest, NewsArticle, UpdateNewsRequest};
use uuid::Uuid;

/// Panel CRUD des articles d'actualité (brouillons compris).
#[component]
pub fn NewsPanel() -> Element {
    let api = ApiService::new();
    let version = use_signal(|| 0u32);
    let resource = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move { api.admin_list_news().await }
        }
    });

    let mut editing = use_signal(|| Option::<Uuid>::None);
    let mut title = use_signal(String::new);
    let mut excerpt = use_signal(String::new);
    let mut content = use_signal(String::new);
    let mut category = use_signal(|| "general".to_string());
    let mut image = use_signal(String::new);
    let mut published = use_signal(|| false);
    let busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    let items: Vec<NewsArticle> = match &*resource.read() {
        Some(Ok(v)) => v.clone(),
        _ => Vec::new(),
    };

    let submit = {
        let api = api.clone();
        move |evt: FormEvent| {
            evt.prevent_default();
            if title().trim().is_empty() || content().trim().is_empty() {
                feedback.set(Some((false, "Titre et contenu sont requis".to_string())));
                return;
            }
            let api = api.clone();
            let mut version = version;
            let mut busy = busy;
            let mut feedback = feedback;
            let mut editing = editing;
            let mut title = title;
            let mut excerpt = excerpt;
            let mut content = content;
            let category = category;
            let mut image = image;
            let mut published = published;
            let editing_id = editing();
            let req = (
                title(),
                excerpt(),
                content(),
                category(),
                image(),
                published(),
            );
            spawn(async move {
                busy.set(true);
                feedback.set(None);
                let result = if let Some(id) = editing_id {
                    api.admin_update_news(
                        id,
                        &UpdateNewsRequest {
                            title: Some(req.0),
                            excerpt: empty_to_none(&req.1),
                            content: Some(req.2),
                            image: empty_to_none(&req.4),
                            category: Some(req.3),
                            published: Some(req.5),
                        },
                    )
                    .await
                    .map(|a| format!("« {} » mis à jour", a.title))
                } else {
                    api.admin_create_news(&CreateNewsRequest {
                        title: req.0,
                        excerpt: empty_to_none(&req.1),
                        content: req.2,
                        image: empty_to_none(&req.4),
                        category: req.3,
                        published: req.5,
                    })
                    .await
                    .map(|a| format!("« {} » créé", a.title))
                };
                match result {
                    Ok(msg) => {
                        feedback.set(Some((true, msg)));
                        editing.set(None);
                        title.set(String::new());
                        excerpt.set(String::new());
                        content.set(String::new());
                        image.set(String::new());
                        published.set(false);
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
        title.set(String::new());
        excerpt.set(String::new());
        content.set(String::new());
        image.set(String::new());
        published.set(false);
    };

    rsx! {
        section { class: "page-card",
            h3 { "Actualités ({items.len()})" }

            form { class: "grid grid-cols-1 md:grid-cols-2 gap-3 mb-4", onsubmit: submit,
                Field { label: "Titre *",
                    input { class: "page-input w-full", value: "{title}", oninput: move |e| title.set(e.value()), required: true }
                }
                Field { label: "Catégorie",
                    input { class: "page-input w-full", value: "{category}", oninput: move |e| category.set(e.value()) }
                }
                Field { label: "Extrait",
                    input { class: "page-input w-full", value: "{excerpt}", oninput: move |e| excerpt.set(e.value()) }
                }
                Field { label: "Image (URL)",
                    input { class: "page-input w-full", value: "{image}", oninput: move |e| image.set(e.value()) }
                }
                Field { label: "Contenu *",
                    textarea {
                        class: "page-input w-full",
                        rows: 4,
                        value: "{content}",
                        oninput: move |e| content.set(e.value()),
                        required: true,
                    }
                }
                Field { label: "Publié",
                    input {
                        class: "page-input",
                        r#type: "checkbox",
                        checked: published(),
                        onchange: move |e| published.set(e.checked()),
                    }
                }
                div { class: "md:col-span-2 flex gap-2",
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
                p { class: "page-empty", "Aucun article." }
            } else {
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr { th { "Titre" } th { "Slug" } th { "Catégorie" } th { "Publié" } th { "" } } }
                        tbody {
                            for a in items.clone() {
                                tr { key: "{a.id}",
                                    td { "{a.title}" }
                                    td { "{a.slug}" }
                                    td { "{news_category_label(&a.category)}" }
                                    td { if a.published { "oui" } else { "brouillon" } }
                                    td { class: "whitespace-nowrap",
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::S,
                                            onclick: {
                                                let a = a.clone();
                                                move |_| {
                                                    editing.set(Some(a.id));
                                                    title.set(a.title.clone());
                                                    excerpt.set(a.excerpt.clone().unwrap_or_default());
                                                    content.set(a.content.clone());
                                                    category.set(a.category.clone());
                                                    image.set(a.image.clone().unwrap_or_default());
                                                    published.set(a.published);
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
                                                let a = a.clone();
                                                move |_| {
                                                    if !confirm_delete("l'article", &a.title) {
                                                        return;
                                                    }
                                                    let api = api.clone();
                                                    let mut version = version;
                                                    let mut busy = busy;
                                                    let mut feedback = feedback;
                                                    let id = a.id;
                                                    let label = a.title.clone();
                                                    spawn(async move {
                                                        busy.set(true);
                                                        match api.admin_delete_news(id).await {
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
