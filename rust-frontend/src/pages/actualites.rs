//! Page blog — liste des actualités : article à la une, filtres par catégorie
//! (chips) et recherche, puis grille de cartes. GET /actualites

use crate::components::blog::{ArticleCard, FeaturedArticle};
use crate::components::layout::Layout;
use crate::services::api::ApiService;
use crate::utils::labels::news_category_label;
use dioxus::prelude::*;

#[component]
pub fn Actualites() -> Element {
    let api = ApiService::new();
    let mut q = use_signal(String::new);
    let mut category = use_signal(|| Option::<String>::None);

    let articles = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_actualites(None, None).await }
        }
    });

    // Filtrage côté client (la liste publiée est courte) : catégorie + texte.
    let filtered = use_memo(move || {
        let q = q.read().to_lowercase();
        let cat = category.read().clone();
        match &*articles.read() {
            Some(Ok(list)) => list
                .iter()
                .filter(|a| cat.as_deref().is_none_or(|c| a.category == c))
                .filter(|a| {
                    q.is_empty()
                        || a.title.to_lowercase().contains(&q)
                        || a.excerpt
                            .as_deref()
                            .is_some_and(|e| e.to_lowercase().contains(&q))
                        || a.content.to_lowercase().contains(&q)
                })
                .cloned()
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    });

    // Catégories réellement présentes dans les articles publiés.
    let categories = use_memo(move || {
        let mut cats: Vec<String> = match &*articles.read() {
            Some(Ok(list)) => list.iter().map(|a| a.category.clone()).collect(),
            _ => Vec::new(),
        };
        cats.sort();
        cats.dedup();
        cats
    });

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "blog-container",
                    header { class: "blog-head",
                        p { class: "blog-kicker", "Blog" }
                        h1 { class: "blog-title", "Actualités du palet en Deux-Sèvres" }
                        p { class: "blog-sub", "Résultats, annonces et règlements : toute la vie du palet en Deux-Sèvres et en Vendée." }
                    }
                    div { class: "blog-toolbar",
                        input {
                            class: "page-input blog-search",
                            r#type: "search",
                            placeholder: "Rechercher un article…",
                            value: "{q}",
                            oninput: move |evt: FormEvent| q.set(evt.value()),
                        }
                        div { class: "blog-chips",
                            button {
                                class: "blog-chip",
                                class: if category.read().is_none() { "active" },
                                onclick: move |_| category.set(None),
                                "Tous"
                            }
                            for c in categories.read().iter() {
                                button {
                                    key: "{c}",
                                    class: "blog-chip",
                                    class: if category.read().as_deref() == Some(c.as_str()) { "active" },
                                    onclick: {
                                        let c = c.clone();
                                        move |_| category.set(Some(c.clone()))
                                    },
                                    "{news_category_label(c)}"
                                }
                            }
                        }
                    }
                    {
                        let list = filtered.read();
                        match &*articles.read() {
                            Some(Ok(_)) if list.is_empty() => rsx! {
                                p { class: "page-empty", "Aucun article ne correspond à votre recherche." }
                            },
                            Some(Ok(_)) => {
                                let featured = list.first();
                                let rest = if featured.is_some() { &list[1..] } else { &list[..] };
                                rsx! {
                                    if let Some(f) = featured {
                                        FeaturedArticle { key: "{f.id}", article: f.clone() }
                                    }
                                    if !rest.is_empty() {
                                        h2 { class: "blog-section-title", "Tous les articles" }
                                        div { class: "blog-grid",
                                            for a in rest {
                                                ArticleCard { key: "{a.id}", article: a.clone() }
                                            }
                                        }
                                    }
                                }
                            }
                            Some(Err(e)) => rsx! { p { class: "page-error", "Erreur : {e}" } },
                            None => rsx! { p { class: "page-empty", "Chargement…" } },
                        }
                    }
                }
            }
        }
    }
}
