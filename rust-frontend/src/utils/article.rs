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
mod tests {
    use super::*;

    #[test]
    fn contenu_vide_donne_zero_bloc() {
        assert!(parse_article_blocks("").is_empty());
        assert!(parse_article_blocks("\n\n  \n\n").is_empty());
    }

    #[test]
    fn un_paragraphe_simple() {
        assert_eq!(
            parse_article_blocks("Bonjour le palet."),
            vec![ArticleBlock::Paragraph("Bonjour le palet.".to_string())]
        );
    }

    #[test]
    fn les_blocs_sont_separes_par_une_ligne_vide() {
        let blocks = parse_article_blocks("Premier.\n\nSecond.\n\n\nTroisième.");
        assert_eq!(
            blocks,
            vec![
                ArticleBlock::Paragraph("Premier.".to_string()),
                ArticleBlock::Paragraph("Second.".to_string()),
                ArticleBlock::Paragraph("Troisième.".to_string()),
            ]
        );
    }

    #[test]
    fn les_sauts_simples_restent_dans_le_paragraphe() {
        let blocks = parse_article_blocks("Ligne un\nLigne deux");
        assert_eq!(
            blocks,
            vec![ArticleBlock::Paragraph("Ligne un\nLigne deux".to_string())]
        );
    }

    #[test]
    fn un_titre_de_section_devient_un_heading() {
        let blocks = parse_article_blocks("## Le règlement\n\nDu texte.");
        assert_eq!(
            blocks,
            vec![
                ArticleBlock::Heading("Le règlement".to_string()),
                ArticleBlock::Paragraph("Du texte.".to_string()),
            ]
        );
    }

    #[test]
    fn un_bloc_de_lignes_a_puces_devient_une_liste() {
        let blocks = parse_article_blocks("- 13 points\n- 15 en finale\n- pas de nul");
        assert_eq!(
            blocks,
            vec![ArticleBlock::List(vec![
                "13 points".to_string(),
                "15 en finale".to_string(),
                "pas de nul".to_string(),
            ])]
        );
    }

    #[test]
    fn un_bloc_mixte_reste_un_paragraphe() {
        // Seules les lignes commençant toutes par "- " forment une liste.
        let blocks = parse_article_blocks("- puce\npas une puce");
        assert_eq!(
            blocks,
            vec![ArticleBlock::Paragraph("- puce\npas une puce".to_string())]
        );
    }
}
