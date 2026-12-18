//! Club endpoint handlers for Palet Vendéen
//!
//! Handles all club-related operations

use actix_web::{web, HttpResponse, Responder};
use palet_shared::{
    paginate_slice, ApiResponse, Club, CreateClubRequest, PaginatedResponse, PaginationParams,
};
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::handlers::error::{bad_request, db_error_response};

use crate::middleware::auth::{check_club_scope, AdminUser, AuthUser};
use crate::services::auth_service::AuthError;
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
