//! Format utilities for Palet Vendéen Frontend

use time::macros::format_description;
use time::OffsetDateTime;

/// Format a date for French locale
pub fn format_date_fr(date: &OffsetDateTime) -> String {
    date.format(&format_description!("[day]/[month]/[year]"))
        .unwrap_or_default()
}

/// Année d'une date (p. ex. pour le copyright du footer).
pub fn year_of(now: &OffsetDateTime) -> i32 {
    now.year()
}

/// Current sports season, e.g. "2026-2027".
///
/// A palet season runs roughly July→June: from July onwards the season is
/// `{year}-{year+1}`, before that `{year-1}-{year}`.
pub fn current_season(now: &OffsetDateTime) -> String {
    let year = now.year();
    if u8::from(now.month()) >= 7 {
        format!("{year}-{}", year + 1)
    } else {
        format!("{}-{}", year - 1, year)
    }
}

#[cfg(test)]
mod tests;
