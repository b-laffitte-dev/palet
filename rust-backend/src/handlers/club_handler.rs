//! Club endpoint handlers for Palet Vendéen
//!
//! Handles all club-related operations

use actix_web::{web, HttpResponse, Responder};
use palet_shared::{
    paginate_slice, ApiResponse, AssignDivisionToClubRequest, Club, ClubDivision,
    CreateClubRequest, Division, PaginatedResponse, PaginationParams,
};
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::handlers::error::{bad_request, db_error_response};

use crate::middleware::auth::{check_club_scope, AdminUser, AuthUser};
use crate::services::auth_service::AuthError;
use crate::services::league_service::ensure_league_exists;
use crate::AppState;

/// Get all clubs — tout compte connecté voit la liste complète des clubs
#[utoipa::path(
    get,
    path = "/clubs",
    tag = "Clubs",
    responses(
        (status = 200, description = "List of all clubs", body = PaginatedResponse<Club>),
        (status = 401, description = "Non authentifié"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_clubs(
    _user: AuthUser,
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> impl Responder {
    // Issue #42 : pagination réelle, 400 sur valeurs invalides.
    let (page, limit) = match params.validated() {
        Ok(p) => p,
        Err(msg) => return bad_request(msg),
    };
    match state.db.clubs.get_clubs().await {
        Ok(clubs) => {
            let (data, pagination) = paginate_slice(&clubs, page, limit);

            HttpResponse::Ok().json(ApiResponse {
                data: PaginatedResponse { data, pagination },
                message: Some("Clubs retrieved successfully".to_string()),
                success: true,
            })
        }
        Err(e) => {
            log::error!("Failed to get clubs: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get clubs".to_string()),
                success: false,
            })
        }
    }
}

/// Get club by ID — hors rôle fédération+, seul le détail de son propre club
/// est accessible (`club_id` du compte), sinon 403.
#[utoipa::path(
    get,
    path = "/clubs/{id}",
    tag = "Clubs",
    params(
        ("id", description = "Club ID")
    ),
    responses(
        (status = 200, description = "Club details", body = Club),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Hors périmètre club (détail réservé à son club ou à la fédération)"),
        (status = 404, description = "Club not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_club(
    user: AuthUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AuthError> {
    check_club_scope(&user.0, *id)?;
    match state.db.clubs.get_club(*id).await {
        Ok(Some(club)) => Ok(HttpResponse::Ok().json(ApiResponse {
            data: club,
            message: Some("Club retrieved successfully".to_string()),
            success: true,
        })),
        Ok(None) => Ok(HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Club not found".to_string()),
            success: false,
        })),
        Err(e) => {
            log::error!("Failed to get club: {:?}", e);
            Ok(HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get club".to_string()),
                success: false,
            }))
        }
    }
}

/// Create a new club — réservé à l'administration (fédération+)
#[utoipa::path(
    post,
    path = "/clubs",
    tag = "Clubs",
    request_body = CreateClubRequest,
    responses(
        (status = 201, description = "Club created", body = Club),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle administrateur (commission) requis"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_club(
    _admin: AdminUser,
    state: web::Data<AppState>,
    request: web::Json<CreateClubRequest>,
) -> impl Responder {
    let request = request.into_inner();
    // Issue #44 : `federation_id` requis doit exister (404 sinon).
    match state
        .db
        .federations
        .get_federation(request.federation_id)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => {
            return HttpResponse::NotFound().json(ApiResponse::<()> {
                data: (),
                message: Some(format!("Fédération {} introuvable", request.federation_id)),
                success: false,
            });
        }
        Err(e) => return db_error_response(e, "lecture de la fédération"),
    }
    // `league_id` requis doit désigner une ligue existante (404 sinon).
    if let Err(e) = ensure_league_exists(&state.db, request.league_id).await {
        return db_error_response(e, "lecture de la ligue");
    }
    // Issue #45 : unicité du code club -> 409 (même pattern que l'email).
    match state.db.clubs.get_club_by_code(&request.code).await {
        Ok(Some(_)) => {
            return HttpResponse::Conflict().json(ApiResponse::<()> {
                data: (),
                message: Some(format!(
                    "Le code \"{}\" est déjà utilisé par un autre club",
                    request.code
                )),
                success: false,
            });
        }
        Ok(None) => {}
        Err(e) => return db_error_response(e, "lecture des clubs"),
    }
    match state.db.clubs.create_club(request).await {
        Ok(club) => HttpResponse::Created().json(ApiResponse {
            data: club,
            message: Some("Club created successfully".to_string()),
            success: true,
        }),
        Err(DatabaseError::ValidationError(msg)) => {
            HttpResponse::BadRequest().json(ApiResponse::<()> {
                data: (),
                message: Some(msg),
                success: false,
            })
        }
        Err(e) => {
            log::error!("Failed to create club: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to create club".to_string()),
                success: false,
            })
        }
    }
}

// ============================================
// CLUB ↔ DIVISIONS (migration 0016)
// ============================================

/// Get divisions assigned to a club — GET /clubs/{id}/divisions
#[utoipa::path(
    get,
    path = "/clubs/{id}/divisions",
    tag = "Clubs",
    params(("id", description = "Club ID")),
    responses(
        (status = 200, description = "Divisions du club", body = Vec<Division>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Hors périmètre club"),
        (status = 404, description = "Club not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_club_divisions(
    user: AuthUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AuthError> {
    check_club_scope(&user.0, *id)?;
    // Verify club exists
    match state.db.clubs.get_club(*id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(ApiResponse::<()> {
                data: (),
                message: Some("Club not found".to_string()),
                success: false,
            }));
        }
        Err(e) => return Ok(db_error_response(e, "lecture du club")),
    }
    match state.db.clubs.get_club_divisions(*id).await {
        Ok(divisions) => Ok(HttpResponse::Ok().json(ApiResponse {
            data: divisions,
            message: Some("Divisions retrieved successfully".to_string()),
            success: true,
        })),
        Err(e) => Ok(db_error_response(e, "lecture des divisions du club")),
    }
}

/// Get division assignments with full details — GET /clubs/{id}/divisions/assignments
#[utoipa::path(
    get,
    path = "/clubs/{id}/divisions/assignments",
    tag = "Clubs",
    params(("id", description = "Club ID")),
    responses(
        (status = 200, description = "Affectations du club", body = Vec<ClubDivision>),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Hors périmètre club"),
        (status = 404, description = "Club not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_club_division_assignments(
    user: AuthUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AuthError> {
    check_club_scope(&user.0, *id)?;
    match state.db.clubs.get_club_division_assignments(*id).await {
        Ok(assignments) => Ok(HttpResponse::Ok().json(ApiResponse {
            data: assignments,
            message: Some("Assignments retrieved successfully".to_string()),
            success: true,
        })),
        Err(e) => Ok(db_error_response(e, "lecture des affectations du club")),
    }
}

/// Assign a division to a club — POST /clubs/{id}/divisions (fédération+)
#[utoipa::path(
    post,
    path = "/clubs/{id}/divisions",
    tag = "Clubs",
    params(("id", description = "Club ID")),
    request_body = AssignDivisionToClubRequest,
    responses(
        (status = 201, description = "Division assigned", body = bool),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle administrateur (commission) requis"),
        (status = 404, description = "Club or division not found"),
        (status = 409, description = "Division déjà affectée à ce club"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn assign_division_to_club(
    _admin: AdminUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<AssignDivisionToClubRequest>,
) -> impl Responder {
    let club_id = *id;
    let division_id = request.into_inner().division_id;
    match state
        .db
        .clubs
        .add_division_to_club(club_id, division_id)
        .await
    {
        Ok(true) => HttpResponse::Created().json(ApiResponse {
            data: true,
            message: Some("Division assigned to club".to_string()),
            success: true,
        }),
        Ok(false) => HttpResponse::Conflict().json(ApiResponse::<()> {
            data: (),
            message: Some("Cette division est déjà affectée à ce club".to_string()),
            success: false,
        }),
        Err(e) => db_error_response(e, "affectation de la division au club"),
    }
}

/// Remove a division from a club — DELETE /clubs/{id}/divisions/{division_id} (fédération+)
#[utoipa::path(
    delete,
    path = "/clubs/{id}/divisions/{division_id}",
    tag = "Clubs",
    params(
        ("id", description = "Club ID"),
        ("division_id", description = "Division ID")
    ),
    responses(
        (status = 200, description = "Division removed", body = bool),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Rôle administrateur (commission) requis"),
        (status = 404, description = "Assignment not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn remove_division_from_club(
    _admin: AdminUser,
    state: web::Data<AppState>,
    path: web::Path<(Uuid, Uuid)>,
) -> impl Responder {
    let (club_id, division_id) = path.into_inner();
    match state
        .db
        .clubs
        .remove_division_from_club(club_id, division_id)
        .await
    {
        Ok(true) => HttpResponse::Ok().json(ApiResponse {
            data: true,
            message: Some("Division removed from club".to_string()),
            success: true,
        }),
        Ok(false) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Cette division n'est pas affectée à ce club".to_string()),
            success: false,
        }),
        Err(e) => db_error_response(e, "retrait de la division du club"),
    }
}
