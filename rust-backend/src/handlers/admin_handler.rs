//! Administration RBAC — réservée au super admin (`SuperAdminUser`) :
//! lister les utilisateurs, changer leur rôle ou leur statut de compte.
//!
//! Règles de protection : un super admin ne peut pas modifier son propre
//! compte (évite de se verrouiller hors de l'application), et la suspension
//! d'un compte révoque immédiatement tous ses refresh tokens.

use crate::handlers::error::bad_request;
use crate::middleware::auth::SuperAdminUser;
use crate::services::auth_service::{AuthError, AuthService};
use crate::AppState;
use actix_web::{web, HttpResponse, Responder};
use palet_shared::{
    ApiResponse, PaginationParams, UpdateUserRoleRequest, UpdateUserStatusRequest, UserProfile,
    UserRole,
};
use uuid::Uuid;

/// Liste tous les comptes (super admin uniquement).
#[utoipa::path(
    get,
    path = "/admin/users",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des utilisateurs", body = Vec<UserProfile>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 500, description = "Internal server error")
    ),
)]
pub async fn list_users(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> Result<impl Responder, AuthError> {
    // Issue #52 : page/limit invalides -> 400 (cohérence avec les autres listes).
    if let Err(msg) = params.validated() {
        return Ok(bad_request(msg));
    }
    let users = state.db.users.list_users().await?;
    let profiles: Vec<UserProfile> = users.iter().map(AuthService::profile_of).collect();
    Ok(HttpResponse::Ok().json(ApiResponse {
        data: profiles,
        message: Some("Utilisateurs récupérés".to_string()),
        success: true,
    }))
}

/// Change le rôle d'un utilisateur (super admin uniquement, jamais soi-même).
#[utoipa::path(
    patch,
    path = "/admin/users/{id}/role",
    tag = "Admin",
    request_body = UpdateUserRoleRequest,
    responses(
        (status = 200, description = "Rôle mis à jour", body = UserProfile),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis ou modification de soi-même"),
        (status = 404, description = "Utilisateur introuvable"),
        (status = 500, description = "Internal server error")
    ),
)]
pub async fn update_user_role(
    admin: SuperAdminUser,
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
    request: web::Json<UpdateUserRoleRequest>,
) -> Result<impl Responder, AuthError> {
    let target = path.into_inner();
    let self_id = Uuid::parse_str(&admin.0.sub)
        .map_err(|_| AuthError::Unauthorized("Claim sub invalide".to_string()))?;
    if target == self_id {
        return Err(AuthError::Forbidden(
            "Impossible de modifier son propre rôle".to_string(),
        ));
    }
    let request = request.into_inner();
    // Issue #33 : un club_id n'a de sens que pour un responsable de club.
    // Il est refusé pour tout autre rôle et forcé à NULL (un fan/joueur ne
    // doit jamais porter de club_id, même posé par un admin par erreur).
    if request.club_id.is_some() && request.role != UserRole::Club {
        return Err(AuthError::Validation(
            "club_id ne peut être renseigné que pour le rôle club".to_string(),
        ));
    }
    let club_id = (request.role == UserRole::Club)
        .then_some(request.club_id)
        .flatten();
    if let Some(cid) = club_id {
        // Le club doit exister, sinon la FK ferait échouer l'UPDATE en 500.
        if state.db.clubs.get_club(cid).await?.is_none() {
            return Err(AuthError::NotFound(format!("Club {cid} introuvable")));
        }
    }
    let user = state
        .db
        .users
        .update_user_role(target, &request.role, club_id, request.license_number)
        .await?;
    // Changement de rôle : on révoque les sessions pour forcer un re-login
    // avec le nouveau rôle dans le JWT.
    state.db.users.revoke_all_user_tokens(target).await?;
    Ok(HttpResponse::Ok().json(ApiResponse {
        data: AuthService::profile_of(&user),
        message: Some("Rôle mis à jour".to_string()),
        success: true,
    }))
}

/// Change le statut d'un compte (super admin uniquement, jamais soi-même).
#[utoipa::path(
    patch,
    path = "/admin/users/{id}/status",
    tag = "Admin",
    request_body = UpdateUserStatusRequest,
    responses(
        (status = 200, description = "Statut mis à jour", body = UserProfile),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis ou modification de soi-même"),
        (status = 404, description = "Utilisateur introuvable"),
        (status = 500, description = "Internal server error")
    ),
)]
pub async fn update_user_status(
    admin: SuperAdminUser,
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
    request: web::Json<UpdateUserStatusRequest>,
) -> Result<impl Responder, AuthError> {
    let target = path.into_inner();
    let self_id = Uuid::parse_str(&admin.0.sub)
        .map_err(|_| AuthError::Unauthorized("Claim sub invalide".to_string()))?;
    if target == self_id {
        return Err(AuthError::Forbidden(
            "Impossible de modifier son propre statut".to_string(),
        ));
    }
    let user = state
        .db
        .users
        .update_user_status(target, &request.status)
        .await?;
    // Compte non actif : révocation immédiate de toutes les sessions.
    if user.status != palet_shared::UserStatus::Active {
        state.db.users.revoke_all_user_tokens(target).await?;
    }
    Ok(HttpResponse::Ok().json(ApiResponse {
        data: AuthService::profile_of(&user),
        message: Some("Statut mis à jour".to_string()),
        success: true,
    }))
}
