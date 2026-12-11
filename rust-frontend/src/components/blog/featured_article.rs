//! Article à la une du blog : grande carte horizontale (image + résumé).

use super::{initial_of, ArticleMedia};
use crate::utils::format::format_date_fr;
use crate::utils::labels::news_category_label;
use dioxus::prelude::*;
use palet_shared::NewsArticle;

#[component]
pub fn FeaturedArticle(article: NewsArticle) -> Element {
    let category = news_category_label(&article.category);
    let date = article
        .published_at
        .map(|d| format_date_fr(&d))
        .unwrap_or_default();
    let author = article
        .author_name
        .clone()
        .unwrap_or_else(|| "Rédaction".to_string());
    let avatar = initial_of(&author);
    rsx! {
        Link { to: "/actualites/{article.id}", key: "{article.id}", class: "blog-featured",
            div { class: "blog-featured-media",
                ArticleMedia { image: article.image.clone(), title: article.title.clone(),
                    span { class: "badge orange blog-badge", "À la une" }
                    span { class: "badge blog-badge", "{category}" }
                }
            }
            div { class: "blog-featured-body",
                h2 { class: "blog-featured-title", "{article.title}" }
                if let Some(excerpt) = &article.excerpt {
                    p { class: "blog-featured-excerpt", "{excerpt}" }
                }
                p { class: "blog-article-meta",
                    span { class: "blog-avatar", "{avatar}" }
                    span { "{author}" }
                    if !date.is_empty() {
                        span { class: "blog-meta-dot", "·" }
                        span { "{date}" }
                    }
                }
                span { class: "blog-card-link", "Lire l'article →" }
            }
        }
    }
}
