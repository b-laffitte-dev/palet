//! Format utilities for Palet Vendéen Frontend

use time::OffsetDateTime;

/// Année d'une date (p. ex. pour le copyright du footer).
pub fn year_of(now: &OffsetDateTime) -> i32 {
    now.year()
}
