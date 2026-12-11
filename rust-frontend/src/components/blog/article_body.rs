//! Corps d'un article de blog : parse le texte brut en blocs (paragraphes,
//! titres `## `, listes `- `) et rend une typographie lisible.

use crate::utils::article::{parse_article_blocks, ArticleBlock};
use dioxus::prelude::*;

#[component]
pub fn ArticleBody(content: String) -> Element {
    let blocks = parse_article_blocks(&content);
    rsx! {
        div { class: "blog-content",
            for (i, block) in blocks.into_iter().enumerate() {
                match block {
                    ArticleBlock::Heading(h) => rsx! { h2 { key: "{i}", "{h}" } },
                    ArticleBlock::Paragraph(p) => rsx! { p { key: "{i}", "{p}" } },
                    ArticleBlock::List(items) => rsx! {
                        ul { key: "{i}",
                            for (j, item) in items.into_iter().enumerate() {
                                li { key: "{j}", "{item}" }
                            }
                        }
                    },
                }
            }
        }
    }
}
