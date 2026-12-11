//! Page détail d'un article — GET /actualites/{id} (publié uniquement),
//! présentée comme un article de blog + suggestions « À lire aussi ».

use crate::components::blog::{initial_of, ArticleBody, ArticleCard};
use crate::components::layout::Layout;
use crate::services::api::ApiService;
use crate::utils::format::format_date_fr;
use crate::utils::labels::news_category_label;
use dioxus::prelude::*;
use uuid::Uuid;

#[component]
pub fn ActualiteDetail(id: String) -> Element {
    let api = ApiService::new();
    let article = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            async move {
                match Uuid::parse_str(&id) {
                    Ok(u) => api.get_actualite(u).await,
                    Err(_) => Err("Identifiant d'article invalide".to_string()),
                }
            }
        }
    });

    // Suggestions : même catégorie, article courant exclu, 3 max.
    let related = use_resource(move || {
        let api = api.clone();
        async move {
            let current = article.read().clone();
            if let Some(Ok(a)) = current {
                let mut list = api.get_actualites(Some(&a.category), None).await?;
                list.retain(|x| x.id != a.id);
                list.truncate(3);
                Ok::<_, String>(list)
            } else {
                Ok::<Vec<palet_shared::NewsArticle>, String>(Vec::new())
            }
        }
    });

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "blog-container blog-container-article",
                    Link { to: "/actualites", class: "blog-back", "← Tous les articles" }
                    match &*article.read() {
                        Some(Ok(a)) => {
                            let category = news_category_label(&a.category);
                            let date = a.published_at.map(|d| format_date_fr(&d)).unwrap_or_default();
                            let author = a.author_name.clone().unwrap_or_else(|| "Rédaction".to_string());
                            let avatar = initial_of(&author);
                            rsx! {
                                article { class: "blog-article",
                                    header { class: "blog-article-head",
                                        span { class: "badge blog-badge", "{category}" }
                                        h1 { class: "blog-article-title", "{a.title}" }
                                        p { class: "blog-article-meta",
                                            span { class: "blog-avatar", "{avatar}" }
                                            span { "{author}" }
                                            if !date.is_empty() {
                                                span { class: "blog-meta-dot", "·" }
                                                span { "{date}" }
                                            }
                                        }
                                    }
                                    if let Some(img) = &a.image {
                                        img { class: "blog-article-hero", src: "{img}", alt: "{a.title}" }
                                    }
                                    ArticleBody { content: a.content.clone() }
                                }
                                match &*related.read() {
                                    Some(Ok(list)) if !list.is_empty() => rsx! {
                                        section { class: "blog-related",
                                            h2 { class: "blog-section-title", "À lire aussi" }
                                            div { class: "blog-grid",
                                                for r in list {
                                                    ArticleCard { key: "{r.id}", article: r.clone() }
                                                }
                                            }
                                        }
                                    },
                                    _ => rsx! {},
                                }
                            }
                        }
                        Some(Err(e)) => rsx! { p { class: "page-error", "Article introuvable : {e}" } },
                        None => rsx! { p { class: "page-empty", "Chargement…" } },
                    }
                }
            }
        }
    }
}
