//! Extracteurs Actix pour protéger les routes :
//! - `AuthUser` : JWT access valide (n'importe quel rôle connecté)
//! - `AdminUser` : rôle fédération ou super_admin (espace fédéral)
//! - `OfficialUser` : fédération ou super_admin (saisie des matchs)
//! - `SuperAdminUser` : super admin uniquement (gestion RBAC des utilisateurs)

use crate::services::auth_service::{validate_token, AuthError, Claims, ACCESS_TOKEN_TYPE};
use crate::AppState;
use actix_web::dev::Payload;
use actix_web::http::header;
use actix_web::{web, Error, FromRequest, HttpRequest};
use palet_shared::{UserRole, UserStatus};
use std::future::Future;
use std::pin::Pin;
use uuid::Uuid;

/// Future boxée des extracteurs (le contrôle du compte en base est async).
type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + 'static>>;

pub async fn extract_access_claims(req: &HttpRequest) -> Result<Claims, AuthError> {
    let Some(state) = req.app_data::<web::Data<AppState>>() else {
        return Err(AuthError::Internal(
            "État de l'application indisponible".to_string(),
        ));
    };
    let Some(auth_header) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return Err(AuthError::Unauthorized(
            "En-tête Authorization manquant".to_string(),
        ));
    };
    let Some(token) = auth_header.strip_prefix("Bearer ") else {
        return Err(AuthError::Unauthorized(
            "Format attendu : Bearer <token>".to_string(),
        ));
    };
    let mut claims = validate_token(&state.config.jwt_secret, token, ACCESS_TOKEN_TYPE)
        .map_err(|_| AuthError::Unauthorized("Token invalide ou expiré".to_string()))?;

    // Issue #34 : un JWT access reste valable 24 h, ce qui laissait un
    // compte suspendu (ou un rôle révoqué) utiliser l'API jusqu'à expiry.
    // Le compte est donc relu en base à chaque requête authentifiée : statut
    // actif exigé, rôle et club_id resynchronisés (décisions admin immédiates).
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AuthError::Unauthorized("Claim sub invalide".to_string()))?;
    let user = state
        .db
        .users
        .find_by_id(user_id)
        .await
        .map_err(|e| AuthError::Internal(format!("lecture du compte: {e}")))?
        .ok_or_else(|| AuthError::Unauthorized("Compte introuvable".to_string()))?;
    if user.status != UserStatus::Active {
        return Err(AuthError::Unauthorized("Compte désactivé".to_string()));
    }
    claims.role = user.role;
    claims.club_id = user.club_id.map(|c| c.to_string());
    Ok(claims)
}

/// Fédération ou super admin : l'administration fédéral englobe tout.
pub fn is_admin(role: &UserRole) -> bool {
    role.at_least(UserRole::Federation)
}

/// Fédération ou super admin : habilités à officier/saisir les matchs.
pub fn is_match_official(role: &UserRole) -> bool {
    role.at_least(UserRole::Federation)
}

/// Gestionnaire de club : rôle club (périmètre = son club_id, vérifié dans le
/// handler) ou supérieur.
pub fn is_club_manager(role: &UserRole) -> bool {
    role.at_least(UserRole::Club)
}

/// ClubAdmin/admin : autorisé à gérer les joueurs/équipes d'un club.
/// Le handler vérifie que `claims.club_id` correspond au club concerné.
pub struct ClubManagerUser(pub Claims);

impl FromRequest for ClubManagerUser {
    type Error = Error;
    type Future = BoxFuture<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            match extract_access_claims(&req).await {
                Ok(claims) if is_club_manager(&claims.role) => Ok(ClubManagerUser(claims)),
                Ok(_) => Err(Error::from(AuthError::Forbidden(
                    "Rôle responsable de club ou administrateur requis".to_string(),
                ))),
                Err(e) => Err(Error::from(e)),
            }
        })
    }
}

/// Vérifie le périmètre club : les admins (fédération+) passent toujours ;
/// hors fédération+, seul un **responsable de club** (`role >= Club`) peut
/// agir sur son propre club. Un fan/joueur — même porteur d'un `club_id`
/// forgé à l'inscription (issue #33) — est refusé.
pub fn check_club_scope(claims: &Claims, club_id: Uuid) -> Result<(), AuthError> {
    if is_admin(&claims.role) {
        return Ok(());
    }
    if !is_club_manager(&claims.role) {
        return Err(AuthError::Forbidden(
            "Rôle responsable de club requis pour ce club".to_string(),
        ));
    }
    match claims
        .club_id
        .as_deref()
        .and_then(|c| Uuid::parse_str(c).ok())
    {
        Some(own) if own == club_id => Ok(()),
        _ => Err(AuthError::Forbidden(
            "Hors de votre club : opération réservée au responsable de ce club".to_string(),
        )),
    }
}

/// Utilisateur authentifié (JWT access valide), quel que soit son rôle.
pub struct AuthUser(pub Claims);

impl FromRequest for AuthUser {
    type Error = Error;
    type Future = BoxFuture<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            extract_access_claims(&req)
                .await
                .map(AuthUser)
                .map_err(Error::from)
        })
    }
}

/// Super admin : accès total, seul habilité à la gestion RBAC des utilisateurs.
pub struct SuperAdminUser(pub Claims);

impl FromRequest for SuperAdminUser {
    type Error = Error;
    type Future = BoxFuture<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            match extract_access_claims(&req).await {
                Ok(claims) if claims.role.is_super_admin() => Ok(SuperAdminUser(claims)),
                Ok(_) => Err(Error::from(AuthError::Forbidden(
                    "Rôle super admin requis".to_string(),
                ))),
                Err(e) => Err(Error::from(e)),
            }
        })
    }
}

/// Administrateur départemental/national (création clubs, championnats, divisions).
pub struct AdminUser(pub Claims);

impl FromRequest for AdminUser {
    type Error = Error;
    type Future = BoxFuture<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            match extract_access_claims(&req).await {
                Ok(claims) if is_admin(&claims.role) => Ok(AdminUser(claims)),
                Ok(_) => Err(Error::from(AuthError::Forbidden(
                    "Rôle administrateur (commission) requis".to_string(),
                ))),
                Err(e) => Err(Error::from(e)),
            }
        })
    }
}

/// Arbitre ou administrateur : autorisé à créer/modifier/saisir des matchs.
pub struct OfficialUser(pub Claims);

impl FromRequest for OfficialUser {
    type Error = Error;
    type Future = BoxFuture<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            match extract_access_claims(&req).await {
                Ok(claims) if is_match_official(&claims.role) => Ok(OfficialUser(claims)),
                Ok(_) => Err(Error::from(AuthError::Forbidden(
                    "Rôle arbitre ou administrateur requis".to_string(),
                ))),
                Err(e) => Err(Error::from(e)),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::auth_service::Claims;

    fn claims(role: UserRole, club_id: Option<Uuid>) -> Claims {
        Claims {
            sub: Uuid::new_v4().to_string(),
            email: "test@example.fr".to_string(),
            role,
            club_id: club_id.map(|c| c.to_string()),
            token_type: "access".to_string(),
            iat: 0,
            exp: 0,
        }
    }

    #[test]
    fn check_club_scope_fan_avec_club_id_forge_refuse() {
        // Régression issue #33 : un fan avec un club_id forgé ne doit pas
        // accéder au détail d'un club.
        let club = Uuid::new_v4();
        for role in [UserRole::Fan, UserRole::Joueur] {
            let res = check_club_scope(&claims(role, Some(club)), club);
            assert!(
                matches!(res, Err(AuthError::Forbidden(_))),
                "{role:?} avec club_id forgé doit être refusé"
            );
        }
    }

    #[test]
    fn check_club_scope_club_manager_autorise_son_propre_club() {
        let mon_club = Uuid::new_v4();
        let autre = Uuid::new_v4();
        assert!(check_club_scope(&claims(UserRole::Club, Some(mon_club)), mon_club).is_ok());
        let res = check_club_scope(&claims(UserRole::Club, Some(mon_club)), autre);
        assert!(matches!(res, Err(AuthError::Forbidden(_))));
        // club manager sans club rattaché : refusé aussi
        let res = check_club_scope(&claims(UserRole::Club, None), mon_club);
        assert!(matches!(res, Err(AuthError::Forbidden(_))));
    }

    #[test]
    fn check_club_scope_federation_et_super_admin_passent_partout() {
        let club = Uuid::new_v4();
        assert!(check_club_scope(&claims(UserRole::Federation, None), club).is_ok());
        assert!(check_club_scope(&claims(UserRole::SuperAdmin, None), club).is_ok());
    }
}
