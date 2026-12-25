//! Types actualités (news) et utilitaire de slug.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct NewsArticle {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub image: Option<String>,
    pub category: String,
    pub author_id: Option<Uuid>,
    /// Nom affiché de l'auteur (jointure users), rempli par le backend.
    #[serde(default)]
    pub author_name: Option<String>,
    pub published: bool,
    #[serde(default, with = "crate::serde_option_rfc3339")]
    pub published_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct CreateNewsRequest {
    pub title: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub image: Option<String>,
    #[serde(default = "default_news_category")]
    pub category: String,
    #[serde(default)]
    pub published: bool,
}

fn default_news_category() -> String {
    "general".to_string()
}

impl CreateNewsRequest {
    /// Normalise (trim) et valide la requête (issue #50) : titre et contenu
    /// requis (non vides après trim), titre limité à 200 caractères.
    ///
    /// Retourne la requête normalisée ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<CreateNewsRequest, String> {
        let mut req = self.clone();
        req.title = req.title.trim().to_string();
        if req.title.is_empty() {
            return Err("Le titre est requis".to_string());
        }
        if req.title.chars().count() > 200 {
            return Err("Le titre dépasse 200 caractères".to_string());
        }
        req.content = req.content.trim().to_string();
        if req.content.is_empty() {
            return Err("Le contenu est requis".to_string());
        }
        Ok(req)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct UpdateNewsRequest {
    pub title: Option<String>,
    pub excerpt: Option<String>,
    pub content: Option<String>,
    pub image: Option<String>,
    pub category: Option<String>,
    pub published: Option<bool>,
}

/// Slug URL depuis un titre : minuscules, accents retirés, non-alphanum → tiret.
pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = true;
    for ch in input.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let mapped = match lower {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'ì' | 'î' | 'ï' => 'i',
            'ò' | 'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        };
        if mapped.is_ascii_alphanumeric() {
            out.push(mapped);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}
