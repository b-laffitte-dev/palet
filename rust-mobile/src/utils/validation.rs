//! Validation utilities for Palet Vendéen Mobile

/// Validate an email address with the strict rule shared by the API and web frontend.
pub fn validate_email(email: &str) -> bool {
    palet_shared::is_valid_email(email)
}

#[cfg(test)]
mod tests;
