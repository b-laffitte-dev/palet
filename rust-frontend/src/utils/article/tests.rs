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
