//! Mise en forme du contenu d'un article de blog (texte brut → blocs).
//!
//! Syntaxe supportée, volontairement minimale (pas de crate markdown) :
//! - les blocs sont séparés par une ligne vide (`\n\n`) ;
//! - un bloc d'une seule ligne commençant par `## ` devient un titre de
//!   section (`h2`) ;
//! - un bloc dont toutes les lignes commencent par `- ` devient une liste
//!   à puces ;
//! - tout le reste est un paragraphe (les sauts de ligne simples sont
//!   conservés et rendus via `white-space: pre-line`).
//!
//! Pure Rust, donc testable hors navigateur.

/// Un bloc de contenu d'article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleBlock {
    /// Titre de section (`## …`).
    Heading(String),
    /// Paragraphe (sauts de ligne internes conservés).
    Paragraph(String),
    /// Liste à puces (lignes `- …`).
    List(Vec<String>),
}

/// Découpe le contenu brut d'un article en blocs affichables.
#[must_use]
pub fn parse_article_blocks(content: &str) -> Vec<ArticleBlock> {
    content
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .map(|block| {
            let lines: Vec<&str> = block.lines().collect();
            if lines.len() == 1 {
                if let Some(title) = lines[0].strip_prefix("## ") {
                    return ArticleBlock::Heading(title.trim().to_string());
                }
            }
            if !lines.is_empty() && lines.iter().all(|l| l.trim_start().starts_with("- ")) {
                return ArticleBlock::List(
                    lines
                        .iter()
                        .map(|l| l.trim_start().trim_start_matches("- ").trim().to_string())
                        .collect(),
                );
            }
            ArticleBlock::Paragraph(block.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests;
