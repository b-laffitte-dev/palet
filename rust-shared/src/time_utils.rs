//! Utilitaires temps partagés.

use time::OffsetDateTime;

/// Get current UTC timestamp
pub fn now_utc() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}
