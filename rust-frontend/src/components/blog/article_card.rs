//! Carte d'article dans la grille du blog.

use super::ArticleMedia;
use crate::utils::format::format_date_fr;
use crate::utils::labels::news_category_label;
use dioxus::prelude::*;
use palet_shared::NewsArticle;

#[component]
pub fn ArticleCard(article: NewsArticle) -> Element {
    let category = news_category_label(&article.category);
    let date = article
        .published_at
        .map(|d| format_date_fr(&d))
        .unwrap_or_default();
    rsx! {
        Link { to: "/actualites/{article.id}", key: "{article.id}", class: "blog-card",
            div { class: "blog-card-media",
                ArticleMedia { image: article.image.clone(), title: article.title.clone(),
                    span { class: "badge blog-badge", "{category}" }
                }
            }
            div { class: "blog-card-body",
                if !date.is_empty() {
                    p { class: "blog-card-meta", "{date}" }
                }
                h3 { class: "blog-card-title", "{article.title}" }
                if let Some(excerpt) = &article.excerpt {
                    p { class: "blog-card-excerpt", "{excerpt}" }
                }
                span { class: "blog-card-link", "Lire l'article →" }
            }
        }
    }
}
