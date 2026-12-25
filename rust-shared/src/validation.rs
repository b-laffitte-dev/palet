//! Validations partagées par plusieurs DTO (format d'email, création de compte).

/// Validation stricte d'une adresse email (issue #41) via la crate
/// `validator` : un seul @, partie locale non vide, domaine avec un point,
/// pas d'espaces ni de caractères de contrôle.
#[must_use]
pub fn is_valid_email(email: &str) -> bool {
    use validator::ValidateEmail;
    if !email.validate_email() {
        return false;
    }
    // La spec HTML5 de `validator` accepte les domaines sans point
    // (ex. user@localhost) : on exige un domaine avec au moins un point.
    match email.rsplit_once('@') {
        Some((_, domain)) => {
            domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
        }
        None => false,
    }
}

/// Validation mutualisée de `RegisterRequest::validated` et
/// `AdminCreateUserRequest::validated` (code initialement dupliqué à
/// l'identique) : normalise l'email (trim + minuscules), puis vérifie
/// l'email, le mot de passe (>= 8 caractères) et le prénom/nom non vides —
/// dans cet ordre, avec les messages d'erreur d'origine (l'email brut est
/// cité dans le message, pas la version normalisée).
///
/// Retourne l'email normalisé ou un message d'erreur pour un 400.
pub(crate) fn validate_new_account(
    raw_email: &str,
    password: &str,
    first_name: &str,
    last_name: &str,
) -> Result<String, String> {
    let email = raw_email.trim().to_lowercase();
    // Issue #41 : validation stricte (remplace le split('@') maison).
    if !is_valid_email(&email) {
        return Err(format!("Adresse email invalide : {raw_email}"));
    }
    if password.len() < 8 {
        return Err("Le mot de passe doit contenir au moins 8 caractères".to_string());
    }
    if first_name.trim().is_empty() || last_name.trim().is_empty() {
        return Err("Le prénom et le nom sont requis".to_string());
    }
    Ok(email)
}
