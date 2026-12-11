//! Composants de la partie blog (actualités) : carte d'article, article à la
//! une, média et corps d'article.

pub mod article_body;
pub mod article_card;
pub mod article_media;
pub mod featured_article;

pub use article_body::ArticleBody;
pub use article_card::ArticleCard;
pub use article_media::ArticleMedia;
pub use featured_article::FeaturedArticle;

/// Initiale affichée dans le média placeholder / l'avatar auteur.
pub fn initial_of(text: &str) -> String {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "P".to_string())
}
