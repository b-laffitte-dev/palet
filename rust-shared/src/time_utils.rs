//! Utilitaires temps et UUID partagés.

use time::OffsetDateTime;
use uuid::Uuid;

/// Generate a new UUID v4
pub fn generate_uuid() -> Uuid {
    Uuid::new_v4()
}

/// Get current UTC timestamp
pub fn now_utc() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// Format date for display
pub fn format_date(date: &OffsetDateTime) -> String {
    date.format(&time::macros::format_description!("[year]-[month]-[day]"))
        .unwrap_or_default()
}

/// Format date and time for display
pub fn format_datetime(date: &OffsetDateTime) -> String {
    date.format(&time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second]"
    ))
    .unwrap_or_default()
}
