//! Média d'un article : image si fournie, sinon placeholder avec l'initiale
//! du titre sur dégradé de marque. Les badges sont passés en `children`.

use super::initial_of;
use dioxus::prelude::*;

#[component]
pub fn ArticleMedia(image: Option<String>, title: String, children: Element) -> Element {
    let initiale = initial_of(&title);
    rsx! {
        div { class: "blog-media",
            if let Some(src) = &image {
                img { src: "{src}", alt: "{title}", loading: "lazy" }
            } else {
                div { class: "blog-media-ph",
                    span { "{initiale}" }
                }
            }
            div { class: "blog-media-badges",
                {children}
            }
        }
    }
}
