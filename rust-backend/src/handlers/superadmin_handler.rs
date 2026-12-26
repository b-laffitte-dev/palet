//! Espace super admin — CRUD complet sur **tous les objets métier** de
//! l'application : utilisateurs (tous rôles), clubs, fédérations, divisions,
//! joueurs, équipes, compétitions (tournois/coupes), championnats, matchs et
//! actualités.
//!
//! Toutes les routes vivent sous `/admin/...` et sont protégées par
//! `SuperAdminUser` (401 sans token, 403 pour tout rôle < super admin).
//!
//! Protection anti-verrouillage : un super admin ne peut ni supprimer son
//! propre compte, ni modifier son propre rôle ou statut via cet espace.

use crate::db::DatabaseError;
use crate::handlers::error::{bad_request, db_error_response};
use crate::middleware::auth::SuperAdminUser;
use crate::models::user::{NewUser, UpdateUserAccount};
use crate::services::auth_service::{hash_password, AuthService};
use crate::services::championship_service::validate_create_championship;
use crate::services::league_service::ensure_league_exists;
use crate::services::palet_rules_service::{
    validate_create_match, validate_update, PaletRulesError,
};
use crate::AppState;
use actix_web::{web, HttpResponse};
use palet_shared::*;
use serde::Serialize;
use uuid::Uuid;

// ============================================
// HELPERS DE RÉPONSE
// ============================================

fn ok<T: Serialize>(data: T, message: &str) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse {
        data,
        message: Some(message.to_string()),
        success: true,
    })
}

fn created<T: Serialize>(data: T, message: &str) -> HttpResponse {
    HttpResponse::Created().json(ApiResponse {
        data,
        message: Some(message.to_string()),
        success: true,
    })
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(ApiResponse::<()> {
        data: (),
        message: Some(message.to_string()),
        success: false,
    })
}

fn conflict(message: String) -> HttpResponse {
    HttpResponse::Conflict().json(ApiResponse::<()> {
        data: (),
        message: Some(message),
        success: false,
    })
}

/// Mappe un `Result<T, DatabaseError>` sur 200 + `ApiResponse` (erreurs via
/// `db_error_response` : 404/400/409/500 propres, sans fuite SQL).
fn respond<T: Serialize>(result: Result<T, DatabaseError>, action: &str) -> HttpResponse {
    match result {
        Ok(v) => ok(v, action),
        Err(e) => db_error_response(e, action),
    }
}

/// Idem avec statut 201 (création).
fn respond_created<T: Serialize>(result: Result<T, DatabaseError>, action: &str) -> HttpResponse {
    match result {
        Ok(v) => created(v, action),
        Err(e) => db_error_response(e, action),
    }
}

/// Idem pour un `Option<T>` : `None` -> 404 avec `not_found_msg`.
fn respond_opt<T: Serialize>(
    result: Result<Option<T>, DatabaseError>,
    action: &str,
    not_found_msg: &str,
) -> HttpResponse {
    match result {
        Ok(Some(v)) => ok(v, action),
        Ok(None) => not_found(not_found_msg),
        Err(e) => db_error_response(e, action),
    }
}

/// Idem pour une suppression (`bool`) : `false` -> 404.
fn respond_deleted(
    result: Result<bool, DatabaseError>,
    action: &str,
    not_found_msg: &str,
) -> HttpResponse {
    match result {
        Ok(true) => ok(true, action),
        Ok(false) => not_found(not_found_msg),
        Err(e) => db_error_response(e, action),
    }
}

fn rules_error(e: PaletRulesError) -> HttpResponse {
    bad_request(e.to_string())
}

/// Issue #52 : les listes `/admin/*` renvoient la liste complète, mais un
/// `page`/`limit` présent et invalide doit être rejeté 400 (cohérence avec
/// les endpoints publics, issue #42) au lieu d'être ignoré silencieusement.
fn pagination_err(params: &web::Query<PaginationParams>) -> Option<HttpResponse> {
    params.validated().err().map(bad_request)
}

/// UUID du compte super admin connecté (depuis le claim `sub`).
fn self_id(admin: &SuperAdminUser) -> Result<Uuid, Box<HttpResponse>> {
    Uuid::parse_str(&admin.0.sub).map_err(|_| {
        Box::new(HttpResponse::Unauthorized().json(ApiResponse::<()> {
            data: (),
            message: Some("Claim sub invalide".to_string()),
            success: false,
        }))
    })
}

// ============================================
// USERS (en complément de admin_handler : list/role/status)
// ============================================

/// Crée un compte avec le rôle de son choix — POST /admin/users
#[utoipa::path(
    post,
    path = "/admin/users",
    tag = "Admin",
    request_body = AdminCreateUserRequest,
    responses(
        (status = 201, description = "Compte créé", body = UserProfile),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
        (status = 409, description = "Email déjà utilisé"),
    ),
)]
pub async fn admin_create_user(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<AdminCreateUserRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    let email = match request.validated() {
        Ok(e) => e,
        Err(m) => return bad_request(m),
    };
    // Issue #33 : club_id réservé au rôle club.
    if request.club_id.is_some() && request.role != UserRole::Club {
        return bad_request("club_id ne peut être renseigné que pour le rôle club".to_string());
    }
    if let Some(cid) = request.club_id {
        match state.db.clubs.get_club(cid).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found(&format!("Club {cid} introuvable")),
            Err(e) => return db_error_response(e, "lecture du club"),
        }
    }
    match state.db.users.find_by_email(&email).await {
        Ok(Some(_)) => return conflict(format!("Un compte existe déjà pour {email}")),
        Ok(None) => {}
        Err(e) => return db_error_response(e, "lecture des utilisateurs"),
    }
    let password_hash = match hash_password(&request.password) {
        Ok(h) => h,
        Err(e) => {
            return db_error_response(DatabaseError::from(e.to_string()), "hash du mot de passe")
        }
    };
    let club_id = (request.role == UserRole::Club)
        .then_some(request.club_id)
        .flatten();
    let new_user = NewUser {
        email,
        password_hash,
        first_name: request.first_name.trim().to_string(),
        last_name: request.last_name.trim().to_string(),
        role: request.role,
        club_id,
        license_number: request.license_number,
        status: request.status.unwrap_or(UserStatus::Active),
    };
    match state.db.users.create_user(new_user).await {
        Ok(user) => created(AuthService::profile_of(&user), "Compte créé avec succès"),
        Err(e) => db_error_response(e, "création du compte"),
    }
}

/// Détail d'un compte — GET /admin/users/{id}
#[utoipa::path(
    get,
    path = "/admin/users/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Profil utilisateur", body = UserProfile),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Utilisateur introuvable"),
    ),
)]
pub async fn admin_get_user(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    let result = state
        .db
        .users
        .find_by_id(*id)
        .await
        .map(|opt| opt.map(|u| AuthService::profile_of(&u)));
    respond_opt(result, "Profil récupéré", "Utilisateur introuvable")
}

/// Mise à jour partielle d'un compte — PUT /admin/users/{id}
///
/// `club_id: null` efface le rattachement club. Si le rôle effectif (rôle
/// demandé, ou rôle actuel si non modifié) n'est pas `club`, `club_id` est
/// forcé à NULL quoi qu'il arrive : un compte non-club ne porte jamais de
/// rattachement club. Un super admin ne peut pas changer son propre rôle
/// ni son propre statut (anti-verrouillage).
#[utoipa::path(
    put,
    path = "/admin/users/{id}",
    tag = "Admin",
    request_body = AdminUpdateUserRequest,
    responses(
        (status = 200, description = "Compte mis à jour", body = UserProfile),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis ou modification de soi-même"),
        (status = 404, description = "Utilisateur ou club introuvable"),
        (status = 409, description = "Email déjà utilisé"),
    ),
)]
pub async fn admin_update_user(
    admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<AdminUpdateUserRequest>,
) -> HttpResponse {
    let target = *id;
    let request = request.into_inner();
    let moi = match self_id(&admin) {
        Ok(s) => s,
        Err(resp) => return *resp,
    };
    if target == moi && (request.role.is_some() || request.status.is_some()) {
        return HttpResponse::Forbidden().json(ApiResponse::<()> {
            data: (),
            message: Some("Impossible de modifier son propre rôle ou statut".to_string()),
            success: false,
        });
    }
    let email = match request.validated() {
        Ok(e) => e,
        Err(m) => return bad_request(m),
    };
    let existing = match state.db.users.find_by_id(target).await {
        Ok(Some(u)) => u,
        Ok(None) => return not_found("Utilisateur introuvable"),
        Err(e) => return db_error_response(e, "lecture de l'utilisateur"),
    };
    // Issue #33 : club_id n'a de sens que pour le rôle club. Au lieu de
    // refuser la requête (400), on force club_id à NULL quand le rôle effectif
    // (rôle visé, ou rôle actuel si non modifié) n'est pas club : la
    // modification passe quelle que soit la combinaison envoyée, et un
    // compte non-club ne garde jamais de rattachement club.
    let effective_role = request.role.unwrap_or(existing.role);
    let club_id = if effective_role == UserRole::Club {
        request.club_id
    } else {
        Some(None)
    };
    if let Some(Some(cid)) = club_id {
        match state.db.clubs.get_club(cid).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found(&format!("Club {cid} introuvable")),
            Err(e) => return db_error_response(e, "lecture du club"),
        }
    }
    if let Some(e) = &email {
        match state.db.users.find_by_email(e).await {
            Ok(Some(other)) if other.id != target => {
                return conflict(format!("Un compte existe déjà pour {e}"));
            }
            Ok(_) => {}
            Err(err) => return db_error_response(err, "lecture des utilisateurs"),
        }
    }
    let password_hash = match &request.password {
        Some(p) => match hash_password(p) {
            Ok(h) => Some(h),
            Err(e) => {
                return db_error_response(
                    DatabaseError::from(e.to_string()),
                    "hash du mot de passe",
                )
            }
        },
        None => None,
    };
    let changes = UpdateUserAccount {
        email,
        first_name: request.first_name.map(|s| s.trim().to_string()),
        last_name: request.last_name.map(|s| s.trim().to_string()),
        password_hash,
        role: request.role,
        club_id,
        license_number: request.license_number,
        status: request.status,
    };
    let updated = match state.db.users.update_user(target, changes).await {
        Ok(u) => u,
        Err(e) => return db_error_response(e, "mise à jour du compte"),
    };
    // Changement de rôle ou de statut : révocation des sessions actives.
    if request.role.is_some() || request.status.is_some() {
        if let Err(e) = state.db.users.revoke_all_user_tokens(target).await {
            return db_error_response(e, "révocation des sessions");
        }
    }
    ok(AuthService::profile_of(&updated), "Compte mis à jour")
}

/// Suppression d'un compte (jamais soi-même) — DELETE /admin/users/{id}
#[utoipa::path(
    delete,
    path = "/admin/users/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Compte supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis ou suppression de soi-même"),
        (status = 404, description = "Utilisateur introuvable"),
    ),
)]
pub async fn admin_delete_user(
    admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    let target = *id;
    let moi = match self_id(&admin) {
        Ok(s) => s,
        Err(resp) => return *resp,
    };
    if target == moi {
        return HttpResponse::Forbidden().json(ApiResponse::<()> {
            data: (),
            message: Some("Impossible de supprimer son propre compte".to_string()),
            success: false,
        });
    }
    // Révocation des sessions avant suppression (le mock n'a pas la CASCADE).
    if let Err(e) = state.db.users.revoke_all_user_tokens(target).await {
        return db_error_response(e, "révocation des sessions");
    }
    respond_deleted(
        state.db.users.delete_user(target).await,
        "Compte supprimé",
        "Utilisateur introuvable",
    )
}

// ============================================
// CLUBS — /admin/clubs
// ============================================

/// Liste tous les clubs — GET /admin/clubs
#[utoipa::path(
    get,
    path = "/admin/clubs",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des clubs", body = Vec<Club>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_clubs(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(state.db.clubs.get_clubs().await, "Clubs récupérés")
}

/// Crée un club — POST /admin/clubs
#[utoipa::path(
    post,
    path = "/admin/clubs",
    tag = "Admin",
    request_body = CreateClubRequest,
    responses(
        (status = 201, description = "Club créé", body = Club),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_create_club(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateClubRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Issue #44 : `federation_id` est requis et doit désigner une fédération
    // existante (sinon 404, comme `club_id` dans admin_create_user).
    match state
        .db
        .federations
        .get_federation(request.federation_id)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(&format!("Fédération {} introuvable", request.federation_id)),
        Err(e) => return db_error_response(e, "lecture de la fédération"),
    }
    // `league_id` requis doit désigner une ligue existante (404 sinon).
    if let Err(e) = ensure_league_exists(&state.db, request.league_id).await {
        return db_error_response(e, "lecture de la ligue");
    }
    // Issue #45 : unicité du code club (check applicatif ; la contrainte
    // UNIQUE clubs_code_unique en base mappe aussi en 409 via 23505).
    match state.db.clubs.get_club_by_code(&request.code).await {
        Ok(Some(_)) => {
            return conflict(format!(
                "Le code \"{}\" est déjà utilisé par un autre club",
                request.code
            ))
        }
        Ok(None) => {}
        Err(e) => return db_error_response(e, "lecture des clubs"),
    }
    respond_created(state.db.clubs.create_club(request).await, "Club créé")
}

/// Détail d'un club — GET /admin/clubs/{id}
#[utoipa::path(
    get,
    path = "/admin/clubs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Club", body = Club),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
    ),
)]
pub async fn admin_get_club(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.clubs.get_club(*id).await,
        "Club récupéré",
        "Club introuvable",
    )
}

/// Mise à jour d'un club — PUT /admin/clubs/{id}
#[utoipa::path(
    put,
    path = "/admin/clubs/{id}",
    tag = "Admin",
    request_body = UpdateClubRequest,
    responses(
        (status = 200, description = "Club mis à jour", body = Club),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
    ),
)]
pub async fn admin_update_club(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateClubRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Issue #44 : un rattachement fédération demandé doit exister (`Some(None)`
    // = détacher, accepté sans contrôle).
    if let Some(Some(federation_id)) = request.federation_id {
        match state.db.federations.get_federation(federation_id).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found(&format!("Fédération {federation_id} introuvable")),
            Err(e) => return db_error_response(e, "lecture de la fédération"),
        }
    }
    // Un rattachement à une autre ligue demandé doit exister (404 sinon).
    if let Some(league_id) = request.league_id {
        if let Err(e) = ensure_league_exists(&state.db, league_id).await {
            return db_error_response(e, "lecture de la ligue");
        }
    }
    respond_opt(
        state.db.clubs.update_club(*id, request).await,
        "Club mis à jour",
        "Club introuvable",
    )
}

/// Suppression d'un club — DELETE /admin/clubs/{id}
#[utoipa::path(
    delete,
    path = "/admin/clubs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Club supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
    ),
)]
pub async fn admin_delete_club(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.clubs.delete_club(*id).await,
        "Club supprimé",
        "Club introuvable",
    )
}

// ============================================
// FEDERATIONS — /admin/federations
// ============================================

/// Liste toutes les fédérations — GET /admin/federations
#[utoipa::path(
    get,
    path = "/admin/federations",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des fédérations", body = Vec<Federation>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_federations(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(
        state.db.federations.get_federations().await,
        "Fédérations récupérées",
    )
}

/// Crée une fédération — POST /admin/federations
#[utoipa::path(
    post,
    path = "/admin/federations",
    tag = "Admin",
    request_body = CreateFederationRequest,
    responses(
        (status = 201, description = "Fédération créée", body = Federation),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 409, description = "Slug déjà utilisé"),
    ),
)]
pub async fn admin_create_federation(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateFederationRequest>,
) -> HttpResponse {
    respond_created(
        state
            .db
            .federations
            .create_federation(request.into_inner())
            .await,
        "Fédération créée",
    )
}

/// Détail d'une fédération — GET /admin/federations/{id}
#[utoipa::path(
    get,
    path = "/admin/federations/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Fédération", body = Federation),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Fédération introuvable"),
    ),
)]
pub async fn admin_get_federation(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.federations.get_federation(*id).await,
        "Fédération récupérée",
        "Fédération introuvable",
    )
}

/// Mise à jour d'une fédération — PUT /admin/federations/{id}
#[utoipa::path(
    put,
    path = "/admin/federations/{id}",
    tag = "Admin",
    request_body = UpdateFederationRequest,
    responses(
        (status = 200, description = "Fédération mise à jour", body = Federation),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Fédération introuvable"),
    ),
)]
pub async fn admin_update_federation(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateFederationRequest>,
) -> HttpResponse {
    respond_opt(
        state
            .db
            .federations
            .update_federation(*id, request.into_inner())
            .await,
        "Fédération mise à jour",
        "Fédération introuvable",
    )
}

/// Suppression d'une fédération — DELETE /admin/federations/{id}
/// (les clubs rattachés passent à `federation_id = NULL`)
#[utoipa::path(
    delete,
    path = "/admin/federations/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Fédération supprimée", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Fédération introuvable"),
    ),
)]
pub async fn admin_delete_federation(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.federations.delete_federation(*id).await,
        "Fédération supprimée",
        "Fédération introuvable",
    )
}

// ============================================
// LEAGUES — /admin/leagues
// ============================================

/// Liste toutes les ligues — GET /admin/leagues
#[utoipa::path(
    get,
    path = "/admin/leagues",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des ligues", body = Vec<League>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_leagues(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(state.db.leagues.get_leagues().await, "Ligues récupérées")
}

/// Crée une ligue — POST /admin/leagues
#[utoipa::path(
    post,
    path = "/admin/leagues",
    tag = "Admin",
    request_body = CreateLeagueRequest,
    responses(
        (status = 201, description = "Ligue créée", body = League),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Fédération introuvable"),
    ),
)]
pub async fn admin_create_league(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateLeagueRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Issue #44 : `federation_id` requis doit exister (404 sinon).
    match state
        .db
        .federations
        .get_federation(request.federation_id)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(&format!("Fédération {} introuvable", request.federation_id)),
        Err(e) => return db_error_response(e, "lecture de la fédération"),
    }
    respond_created(state.db.leagues.create_league(request).await, "Ligue créée")
}

/// Détail d'une ligue — GET /admin/leagues/{id}
#[utoipa::path(
    get,
    path = "/admin/leagues/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Ligue", body = League),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Ligue introuvable"),
    ),
)]
pub async fn admin_get_league(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.leagues.get_league(*id).await,
        "Ligue récupérée",
        "Ligue introuvable",
    )
}

/// Mise à jour d'une ligue — PUT /admin/leagues/{id}
#[utoipa::path(
    put,
    path = "/admin/leagues/{id}",
    tag = "Admin",
    request_body = UpdateLeagueRequest,
    responses(
        (status = 200, description = "Ligue mise à jour", body = League),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Ligue ou fédération introuvable"),
    ),
)]
pub async fn admin_update_league(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateLeagueRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Un rattachement à une autre fédération demandé doit exister
    // (`Some(None)` = détacher, accepté sans contrôle).
    if let Some(Some(federation_id)) = request.federation_id {
        match state.db.federations.get_federation(federation_id).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found(&format!("Fédération {federation_id} introuvable")),
            Err(e) => return db_error_response(e, "lecture de la fédération"),
        }
    }
    respond_opt(
        state.db.leagues.update_league(*id, request).await,
        "Ligue mise à jour",
        "Ligue introuvable",
    )
}

/// Suppression d'une ligue — DELETE /admin/leagues/{id}
/// (bloquée 409 tant que des divisions/clubs/championnats y sont rattachés)
#[utoipa::path(
    delete,
    path = "/admin/leagues/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Ligue supprimée", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Ligue introuvable"),
        (status = 409, description = "Des ressources liées existent"),
    ),
)]
pub async fn admin_delete_league(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.leagues.delete_league(*id).await,
        "Ligue supprimée",
        "Ligue introuvable",
    )
}

// ============================================
// DIVISIONS — /admin/divisions
// ============================================

/// Liste toutes les divisions — GET /admin/divisions
#[utoipa::path(
    get,
    path = "/admin/divisions",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des divisions", body = Vec<Division>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_divisions(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(
        state.db.divisions.get_divisions(None).await,
        "Divisions récupérées",
    )
}

/// Crée une division — POST /admin/divisions
#[utoipa::path(
    post,
    path = "/admin/divisions",
    tag = "Admin",
    request_body = CreateDivisionRequest,
    responses(
        (status = 201, description = "Division créée", body = Division),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_create_division(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateDivisionRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // La ligue de rattachement doit exister (404 sinon, issue #44).
    if let Err(e) = ensure_league_exists(&state.db, request.league_id).await {
        return db_error_response(e, "lecture de la ligue");
    }
    respond_created(
        state.db.divisions.create_division(request).await,
        "Division créée",
    )
}

/// Détail d'une division — GET /admin/divisions/{id}
#[utoipa::path(
    get,
    path = "/admin/divisions/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Division", body = Division),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Division introuvable"),
    ),
)]
pub async fn admin_get_division(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.divisions.get_division(*id).await,
        "Division récupérée",
        "Division introuvable",
    )
}

/// Mise à jour d'une division — PUT /admin/divisions/{id}
#[utoipa::path(
    put,
    path = "/admin/divisions/{id}",
    tag = "Admin",
    request_body = UpdateDivisionRequest,
    responses(
        (status = 200, description = "Division mise à jour", body = Division),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Division introuvable"),
    ),
)]
pub async fn admin_update_division(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateDivisionRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Un rattachement à une autre ligue demandé doit exister (404 sinon).
    if let Some(league_id) = request.league_id {
        if let Err(e) = ensure_league_exists(&state.db, league_id).await {
            return db_error_response(e, "lecture de la ligue");
        }
    }
    respond_opt(
        state.db.divisions.update_division(*id, request).await,
        "Division mise à jour",
        "Division introuvable",
    )
}

/// Suppression d'une division — DELETE /admin/divisions/{id}
#[utoipa::path(
    delete,
    path = "/admin/divisions/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Division supprimée", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Division introuvable"),
    ),
)]
pub async fn admin_delete_division(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.divisions.delete_division(*id).await,
        "Division supprimée",
        "Division introuvable",
    )
}

// ============================================
// JOUEURS — /admin/joueurs
// ============================================

/// Liste tous les joueurs — GET /admin/joueurs
#[utoipa::path(
    get,
    path = "/admin/joueurs",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des joueurs", body = Vec<Player>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_players(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(state.db.players.get_players().await, "Joueurs récupérés")
}

/// Crée un joueur — POST /admin/joueurs
#[utoipa::path(
    post,
    path = "/admin/joueurs",
    tag = "Admin",
    request_body = CreatePlayerRequest,
    responses(
        (status = 201, description = "Joueur créé", body = Player),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
    ),
)]
pub async fn admin_create_player(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreatePlayerRequest>,
) -> HttpResponse {
    let mut request = request.into_inner();
    // Issue #46 : validation du format de l'email (comme pour les comptes).
    let email = match request.validated() {
        Ok(e) => e,
        Err(m) => return bad_request(m),
    };
    request.email = email;
    match state.db.clubs.get_club(request.club_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(&format!("Club {} introuvable", request.club_id)),
        Err(e) => return db_error_response(e, "lecture du club"),
    }
    respond_created(state.db.players.create_player(request).await, "Joueur créé")
}

/// Détail d'un joueur — GET /admin/joueurs/{id}
#[utoipa::path(
    get,
    path = "/admin/joueurs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Joueur", body = Player),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Joueur introuvable"),
    ),
)]
pub async fn admin_get_player(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.players.get_player(*id).await,
        "Joueur récupéré",
        "Joueur introuvable",
    )
}

/// Mise à jour complète d'un joueur — PUT /admin/joueurs/{id}
/// (remplacement complet, comme `PUT /joueurs/{id}` : body `CreatePlayerRequest`)
#[utoipa::path(
    put,
    path = "/admin/joueurs/{id}",
    tag = "Admin",
    request_body = CreatePlayerRequest,
    responses(
        (status = 200, description = "Joueur mis à jour", body = Player),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Joueur ou club introuvable"),
    ),
)]
pub async fn admin_update_player(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<CreatePlayerRequest>,
) -> HttpResponse {
    let mut request = request.into_inner();
    // Issue #46 : validation du format de l'email (comme pour les comptes).
    let email = match request.validated() {
        Ok(e) => e,
        Err(m) => return bad_request(m),
    };
    request.email = email;
    match state.db.clubs.get_club(request.club_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(&format!("Club {} introuvable", request.club_id)),
        Err(e) => return db_error_response(e, "lecture du club"),
    }
    respond_opt(
        state.db.players.update_player(*id, request).await,
        "Joueur mis à jour",
        "Joueur introuvable",
    )
}

/// Suppression d'un joueur — DELETE /admin/joueurs/{id}
#[utoipa::path(
    delete,
    path = "/admin/joueurs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Joueur supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Joueur introuvable"),
    ),
)]
pub async fn admin_delete_player(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.players.delete_player(*id).await,
        "Joueur supprimé",
        "Joueur introuvable",
    )
}

// ============================================
// EQUIPES — /admin/equipes
// ============================================

/// Liste toutes les équipes — GET /admin/equipes
#[utoipa::path(
    get,
    path = "/admin/equipes",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des équipes", body = Vec<Team>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_teams(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(state.db.teams.get_teams().await, "Équipes récupérées")
}

/// Crée une équipe — POST /admin/equipes
#[utoipa::path(
    post,
    path = "/admin/equipes",
    tag = "Admin",
    request_body = CreateTeamRequest,
    responses(
        (status = 201, description = "Équipe créée", body = Team),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Club introuvable"),
    ),
)]
pub async fn admin_create_team(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateTeamRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    match state.db.clubs.get_club(request.club_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(&format!("Club {} introuvable", request.club_id)),
        Err(e) => return db_error_response(e, "lecture du club"),
    }
    respond_created(
        state
            .db
            .teams
            .create_team(
                request.name,
                request.club_id,
                request.division_id,
                request.captain_id,
            )
            .await,
        "Équipe créée",
    )
}

/// Détail d'une équipe — GET /admin/equipes/{id}
#[utoipa::path(
    get,
    path = "/admin/equipes/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Équipe", body = Team),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Équipe introuvable"),
    ),
)]
pub async fn admin_get_team(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.teams.get_team(*id).await,
        "Équipe récupérée",
        "Équipe introuvable",
    )
}

/// Mise à jour d'une équipe — PUT /admin/equipes/{id}
#[utoipa::path(
    put,
    path = "/admin/equipes/{id}",
    tag = "Admin",
    request_body = UpdateTeamRequest,
    responses(
        (status = 200, description = "Équipe mise à jour", body = Team),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Équipe introuvable"),
    ),
)]
pub async fn admin_update_team(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateTeamRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    respond_opt(
        state
            .db
            .teams
            .update_team(
                *id,
                request.name,
                request.division_id,
                request.captain_id,
                None,
                request.status,
            )
            .await,
        "Équipe mise à jour",
        "Équipe introuvable",
    )
}

/// Suppression d'une équipe — DELETE /admin/equipes/{id}
#[utoipa::path(
    delete,
    path = "/admin/equipes/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Équipe supprimée", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Équipe introuvable"),
    ),
)]
pub async fn admin_delete_team(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.teams.delete_team(*id).await,
        "Équipe supprimée",
        "Équipe introuvable",
    )
}

// ============================================
// COMPETITIONS (tournois, coupes, opens) — /admin/competitions
// ============================================

/// Liste toutes les compétitions — GET /admin/competitions
#[utoipa::path(
    get,
    path = "/admin/competitions",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des compétitions", body = Vec<CompetitionEvent>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_competitions(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(
        state
            .db
            .competitions
            .get_competitions(None, None, None)
            .await,
        "Compétitions récupérées",
    )
}

/// Crée une compétition (tournoi/coupe/open) — POST /admin/competitions
#[utoipa::path(
    post,
    path = "/admin/competitions",
    tag = "Admin",
    request_body = CreateCompetitionRequest,
    responses(
        (status = 201, description = "Compétition créée", body = CompetitionEvent),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_create_competition(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateCompetitionRequest>,
) -> HttpResponse {
    respond_created(
        state
            .db
            .competitions
            .create_competition(request.into_inner())
            .await,
        "Compétition créée",
    )
}

/// Détail d'une compétition — GET /admin/competitions/{id}
#[utoipa::path(
    get,
    path = "/admin/competitions/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Compétition", body = CompetitionEvent),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Compétition introuvable"),
    ),
)]
pub async fn admin_get_competition(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.competitions.get_competition(*id).await,
        "Compétition récupérée",
        "Compétition introuvable",
    )
}

/// Mise à jour d'une compétition — PUT /admin/competitions/{id}
#[utoipa::path(
    put,
    path = "/admin/competitions/{id}",
    tag = "Admin",
    request_body = UpdateCompetitionRequest,
    responses(
        (status = 200, description = "Compétition mise à jour", body = CompetitionEvent),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Compétition introuvable"),
    ),
)]
pub async fn admin_update_competition(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateCompetitionRequest>,
) -> HttpResponse {
    respond_opt(
        state
            .db
            .competitions
            .update_competition(*id, request.into_inner())
            .await,
        "Compétition mise à jour",
        "Compétition introuvable",
    )
}

/// Suppression d'une compétition — DELETE /admin/competitions/{id}
#[utoipa::path(
    delete,
    path = "/admin/competitions/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Compétition supprimée", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Compétition introuvable"),
    ),
)]
pub async fn admin_delete_competition(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.competitions.delete_competition(*id).await,
        "Compétition supprimée",
        "Compétition introuvable",
    )
}

// ============================================
// CHAMPIONNATS — /admin/championnats
// ============================================

/// Liste tous les championnats — GET /admin/championnats
#[utoipa::path(
    get,
    path = "/admin/championnats",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des championnats", body = Vec<Championship>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_championships(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(
        state.db.championships.get_championships().await,
        "Championnats récupérés",
    )
}

/// Crée un championnat — POST /admin/championnats
#[utoipa::path(
    post,
    path = "/admin/championnats",
    tag = "Admin",
    request_body = CreateChampionshipRequest,
    responses(
        (status = 201, description = "Championnat créé", body = Championship),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_create_championship(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateChampionshipRequest>,
) -> HttpResponse {
    // Issue #49 : validation métier avant insert (champs requis, total_journees
    // > 0, divisions non vide, organisateur existant, unicité league/season/name).
    let request = match request.into_inner().validated() {
        Ok(r) => r,
        Err(m) => return bad_request(m),
    };
    if let Err(e) = validate_create_championship(&state.db, &request).await {
        return db_error_response(e, "création du championnat");
    }
    respond_created(
        state.db.championships.create_championship(request).await,
        "Championnat créé",
    )
}

/// Détail d'un championnat — GET /admin/championnats/{id}
#[utoipa::path(
    get,
    path = "/admin/championnats/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Championnat", body = Championship),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Championnat introuvable"),
    ),
)]
pub async fn admin_get_championship(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.championships.get_championship(*id).await,
        "Championnat récupéré",
        "Championnat introuvable",
    )
}

/// Mise à jour d'un championnat — PUT /admin/championnats/{id}
#[utoipa::path(
    put,
    path = "/admin/championnats/{id}",
    tag = "Admin",
    request_body = UpdateChampionshipRequest,
    responses(
        (status = 200, description = "Championnat mis à jour", body = Championship),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Championnat introuvable"),
    ),
)]
pub async fn admin_update_championship(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateChampionshipRequest>,
) -> HttpResponse {
    respond_opt(
        state
            .db
            .championships
            .update_championship(*id, request.into_inner())
            .await,
        "Championnat mis à jour",
        "Championnat introuvable",
    )
}

/// Suppression d'un championnat — DELETE /admin/championnats/{id}
#[utoipa::path(
    delete,
    path = "/admin/championnats/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Championnat supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Championnat introuvable"),
    ),
)]
pub async fn admin_delete_championship(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.championships.delete_championship(*id).await,
        "Championnat supprimé",
        "Championnat introuvable",
    )
}

// ============================================
// MATCHS — /admin/matchs
// ============================================

/// Liste tous les matchs — GET /admin/matchs
#[utoipa::path(
    get,
    path = "/admin/matchs",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des matchs", body = Vec<Match>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_matches(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(state.db.matches.get_matches().await, "Matchs récupérés")
}

/// Crée un match — POST /admin/matchs (mêmes règles que la saisie arbitre)
#[utoipa::path(
    post,
    path = "/admin/matchs",
    tag = "Admin",
    request_body = CreateMatchRequest,
    responses(
        (status = 201, description = "Match créé", body = Match),
        (status = 400, description = "Règle métier non respectée"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Compétition ou équipe introuvable"),
    ),
)]
pub async fn admin_create_match(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateMatchRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Règle métier : exactement un parent (championnat OU tournoi).
    if let Err(msg) = request.validate_parent() {
        return bad_request(msg);
    }
    if let Err(e) = validate_create_match(request.team1_id, request.team2_id, request.best_of) {
        return rules_error(e);
    }
    if let Some(championship_id) = request.championship_id {
        match state
            .db
            .championships
            .get_championship(championship_id)
            .await
        {
            Ok(Some(_)) => {}
            Ok(None) => return not_found("Championnat introuvable"),
            Err(e) => return db_error_response(e, "lecture championnat"),
        }
    }
    if let Some(tournament_id) = request.tournament_id {
        match state.db.competitions.get_competition(tournament_id).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found("Tournoi introuvable"),
            Err(e) => return db_error_response(e, "lecture tournoi"),
        }
    }
    for team_id in [request.team1_id, request.team2_id] {
        match state.db.teams.get_team(team_id).await {
            Ok(Some(_)) => {}
            Ok(None) => return not_found(&format!("Équipe {team_id} introuvable")),
            Err(e) => return db_error_response(e, "lecture équipe"),
        }
    }
    respond_created(state.db.matches.create_match(request).await, "Match créé")
}

/// Détail d'un match — GET /admin/matchs/{id}
#[utoipa::path(
    get,
    path = "/admin/matchs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Match", body = Match),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Match introuvable"),
    ),
)]
pub async fn admin_get_match(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.matches.get_match(*id).await,
        "Match récupéré",
        "Match introuvable",
    )
}

/// Mise à jour d'un match (scores, statut, vainqueur, vérification) — PUT /admin/matchs/{id}
#[utoipa::path(
    put,
    path = "/admin/matchs/{id}",
    tag = "Admin",
    request_body = UpdateMatchRequest,
    responses(
        (status = 200, description = "Match mis à jour", body = Match),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Match introuvable"),
    ),
)]
pub async fn admin_update_match(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateMatchRequest>,
) -> HttpResponse {
    let request = request.into_inner();
    // Issue #48 : mêmes règles que PUT /matchs/{id} (issue #35) — cohérence
    // vainqueur/score, cible 13/15 pour terminer, pas de retour arrière.
    let m = match state.db.matches.get_match(*id).await {
        Ok(Some(m)) => m,
        Ok(None) => return not_found("Match introuvable"),
        Err(e) => return db_error_response(e, "lecture du match"),
    };
    if let Err(e) = validate_update(&m, &request) {
        return rules_error(e);
    }
    respond_opt(
        state.db.matches.update_match(*id, request).await,
        "Match mis à jour",
        "Match introuvable",
    )
}

/// Suppression d'un match — DELETE /admin/matchs/{id}
#[utoipa::path(
    delete,
    path = "/admin/matchs/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Match supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Match introuvable"),
    ),
)]
pub async fn admin_delete_match(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.matches.delete_match(*id).await,
        "Match supprimé",
        "Match introuvable",
    )
}

// ============================================
// ACTUALITES — /admin/actualites
// ============================================

/// Liste tous les articles (brouillons compris) — GET /admin/actualites
#[utoipa::path(
    get,
    path = "/admin/actualites",
    tag = "Admin",
    responses(
        (status = 200, description = "Liste des actualités", body = Vec<NewsArticle>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_list_news(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> HttpResponse {
    if let Some(resp) = pagination_err(&params) {
        return resp;
    }
    respond(
        state.db.news.get_all_articles().await,
        "Actualités récupérées",
    )
}

/// Crée un article (auteur = super admin connecté) — POST /admin/actualites
#[utoipa::path(
    post,
    path = "/admin/actualites",
    tag = "Admin",
    request_body = CreateNewsRequest,
    responses(
        (status = 201, description = "Article créé", body = NewsArticle),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
    ),
)]
pub async fn admin_create_news(
    admin: SuperAdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateNewsRequest>,
) -> HttpResponse {
    let author_id = match self_id(&admin) {
        Ok(s) => s,
        Err(resp) => return *resp,
    };
    // Issue #50 : titre et contenu requis (non vides après trim) -> 400.
    let request = match request.into_inner().validated() {
        Ok(r) => r,
        Err(m) => return bad_request(m),
    };
    respond_created(
        state.db.news.create_article(request, author_id).await,
        "Article créé",
    )
}

/// Détail d'un article — GET /admin/actualites/{id}
#[utoipa::path(
    get,
    path = "/admin/actualites/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Article", body = NewsArticle),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Article introuvable"),
    ),
)]
pub async fn admin_get_news(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_opt(
        state.db.news.get_article(*id).await,
        "Article récupéré",
        "Article introuvable",
    )
}

/// Mise à jour d'un article — PUT /admin/actualites/{id}
#[utoipa::path(
    put,
    path = "/admin/actualites/{id}",
    tag = "Admin",
    request_body = UpdateNewsRequest,
    responses(
        (status = 200, description = "Article mis à jour", body = NewsArticle),
        (status = 400, description = "Corps invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Article introuvable"),
    ),
)]
pub async fn admin_update_news(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateNewsRequest>,
) -> HttpResponse {
    respond_opt(
        state
            .db
            .news
            .update_article(*id, request.into_inner())
            .await,
        "Article mis à jour",
        "Article introuvable",
    )
}

/// Suppression d'un article — DELETE /admin/actualites/{id}
#[utoipa::path(
    delete,
    path = "/admin/actualites/{id}",
    tag = "Admin",
    responses(
        (status = 200, description = "Article supprimé", body = ApiResponse<bool>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle super admin requis"),
        (status = 404, description = "Article introuvable"),
    ),
)]
pub async fn admin_delete_news(
    _admin: SuperAdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> HttpResponse {
    respond_deleted(
        state.db.news.delete_article(*id).await,
        "Article supprimé",
        "Article introuvable",
    )
}
