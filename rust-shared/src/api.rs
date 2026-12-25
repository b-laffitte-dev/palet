//! Types de réponse d'API (enveloppes, pagination, santé, recherche, notifications).

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::club::Club;
use crate::competition::CompetitionEvent;
use crate::news::NewsArticle;
use crate::player::Player;
use crate::team::Team;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: Option<String>,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct ApiError {
    pub message: String,
    pub code: String,
    pub status_code: u16,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct Pagination {
    pub current: i64,
    pub total: i64,
    pub page_size: i64,
    pub total_items: i64,
    pub has_next: bool,
    pub has_previous: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: Pagination,
}

/// Paramètres de pagination `?page=&limit=` (issue #42).
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

/// Défauts et bornes : page >= 1 (défaut 1), 1 <= limit <= 100 (défaut 20).
pub const DEFAULT_PAGE: i64 = 1;
pub const DEFAULT_LIMIT: i64 = 20;
pub const MAX_LIMIT: i64 = 100;

impl PaginationParams {
    /// Retourne `(page, limit)` validés ou un message d'erreur pour un 400.
    pub fn validated(&self) -> Result<(i64, i64), String> {
        let page = self.page.unwrap_or(DEFAULT_PAGE);
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        if page < 1 {
            return Err(format!("Paramètre page invalide : {page} (attendu >= 1)"));
        }
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!(
                "Paramètre limit invalide : {limit} (attendu entre 1 et {MAX_LIMIT})"
            ));
        }
        Ok((page, limit))
    }
}

impl Pagination {
    /// Construit une `Pagination` réelle à partir du nombre total d'items.
    #[must_use]
    pub fn compute(total_items: i64, page: i64, page_size: i64) -> Self {
        let total = if total_items <= 0 {
            0
        } else {
            (total_items + page_size - 1) / page_size
        };
        Pagination {
            current: page,
            total,
            page_size,
            total_items,
            has_next: page < total,
            has_previous: page > 1,
        }
    }
}

/// Découpe une liste en page et construit la `Pagination` réelle (issue #42).
#[must_use]
pub fn paginate_slice<T: Clone>(items: &[T], page: i64, limit: i64) -> (Vec<T>, Pagination) {
    let total_items = items.len() as i64;
    let start = (page - 1) * limit;
    let data = if start >= total_items {
        Vec::new()
    } else {
        let end = (start + limit).min(total_items) as usize;
        items[start as usize..end].to_vec()
    };
    let pagination = Pagination::compute(total_items, page, limit);
    (data, pagination)
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct HealthCheck {
    pub statut: String,
    pub version: String,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub database: DatabaseStatus,
    pub cache: CacheStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseStatus {
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CacheStatus {
    Connected,
    Disconnected,
}

/// Résultat global de la recherche — GET /recherche?q=
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq, Default)]
pub struct SearchResults {
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
    pub teams: Vec<Team>,
    pub competitions: Vec<CompetitionEvent>,
    pub news: Vec<NewsArticle>,
}

/// Notification in-app — table `notifications`.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct AppNotification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub link: Option<String>,
    pub read: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Compteur de notifications non lues — GET /notifications/count
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct UnreadCount {
    pub unread: i64,
}
