//! Validation utilities for Palet Vendéen Frontend

/// Validate an email address — même règle stricte que l'API (issue #41) :
/// on délègue au validateur partagé de `palet-shared`.
pub fn validate_email(email: &str) -> bool {
    palet_shared::is_valid_email(email)
}
