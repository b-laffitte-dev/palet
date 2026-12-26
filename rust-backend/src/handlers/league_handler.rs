//! League endpoint handlers — lecture publique du référentiel des ligues.
//!
//! Les ligues (départementales) sont rattachées à une fédération et portent
//! les divisions, clubs et championnats (`league_id`). Le frontend résout les
//! noms de ligues via `GET /leagues` ; le CRUD est réservé au super admin
//! (`/admin/leagues`, voir `superadmin_handler`).

use actix_web::{web, HttpResponse, Responder};
use palet_shared::{ApiResponse, League};
use uuid::Uuid;

use crate::AppState;

/// Get all leagues — lecture publique (référentiel pour résoudre les noms).
#[utoipa::path(
    get,
    path = "/leagues",
    tag = "Leagues",
    responses(
        (status = 200, description = "List of leagues", body = Vec<League>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_leagues(state: web::Data<AppState>) -> impl Responder {
    match state.db.leagues.get_leagues().await {
        Ok(leagues) => HttpResponse::Ok().json(ApiResponse {
            data: leagues,
            message: Some("Leagues retrieved successfully".to_string()),
            success: true,
        }),
        Err(e) => {
            log::error!("Failed to get leagues: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get leagues".to_string()),
                success: false,
            })
        }
    }
}

/// Get a league by ID — lecture publique.
#[utoipa::path(
    get,
    path = "/leagues/{id}",
    tag = "Leagues",
    params(
        ("id", description = "League ID")
    ),
    responses(
        (status = 200, description = "League details", body = League),
        (status = 404, description = "League not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_league(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    match state.db.leagues.get_league(*id).await {
        Ok(Some(league)) => HttpResponse::Ok().json(ApiResponse {
            data: league,
            message: Some("League retrieved successfully".to_string()),
            success: true,
        }),
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("League not found".to_string()),
            success: false,
        }),
        Err(e) => {
            log::error!("Failed to get league: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get league".to_string()),
                success: false,
            })
        }
    }
}
