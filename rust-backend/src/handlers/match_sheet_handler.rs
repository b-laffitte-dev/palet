//! Feuille de match officielle (Commission Deux-Sévrienne du Palet).
//!
//! - GET    /matchs/{id}/feuille  (public)       : consulte la feuille de match
//! - PUT    /matchs/{id}/feuille  (official+)    : crée ou met à jour la feuille
//! - DELETE /matchs/{id}/feuille  (official+)    : supprime la feuille

use actix_web::{web, HttpResponse, Responder};
use palet_shared::{ApiResponse, MatchSheet, UpsertMatchSheetRequest};
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::handlers::error::db_error_response;
use crate::middleware::auth::OfficialUser;
use crate::AppState;

/// Récupère la feuille de match d'un match.
#[utoipa::path(
    get,
    path = "/matchs/{id}/feuille",
    tag = "Feuilles de match",
    params(("id", description = "Match ID")),
    responses(
        (status = 200, description = "Feuille de match", body = MatchSheet),
        (status = 404, description = "Match ou feuille introuvable")
    )
)]
pub async fn get_match_sheet(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    // Le match doit exister
    if state
        .db
        .matches
        .get_match(*id)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Match introuvable".to_string()),
            success: false,
        });
    }

    match state.db.match_sheets.get_by_match_id(*id).await {
        Ok(Some(sheet)) => HttpResponse::Ok().json(ApiResponse {
            data: sheet,
            message: Some("Feuille de match récupérée".to_string()),
            success: true,
        }),
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Feuille de match introuvable".to_string()),
            success: false,
        }),
        Err(e) => {
            log::error!("Failed to get match sheet: {:?}", e);
            db_error_response(e, "lecture de la feuille de match")
        }
    }
}

/// Crée ou met à jour la feuille de match d'un match (upsert).
///
/// Réservé aux officiels (fédération, super admin) et aux responsables
/// des clubs engagés dans le match.
#[utoipa::path(
    put,
    path = "/matchs/{id}/feuille",
    tag = "Feuilles de match",
    params(("id", description = "Match ID")),
    request_body = UpsertMatchSheetRequest,
    responses(
        (status = 200, description = "Feuille de match enregistrée", body = MatchSheet),
        (status = 400, description = "Requête invalide"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Hors périmètre"),
        (status = 404, description = "Match introuvable")
    )
)]
pub async fn upsert_match_sheet(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    body: web::Json<UpsertMatchSheetRequest>,
) -> impl Responder {
    // Le match doit exister
    let match_opt = match state.db.matches.get_match(*id).await {
        Ok(m) => m,
        Err(e) => return db_error_response(e, "lecture du match"),
    };
    let Some(m) = match_opt else {
        return HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Match introuvable".to_string()),
            success: false,
        });
    };

    // Validation : les clubs de la feuille doivent correspondre aux équipes du match
    let req = body.into_inner();
    if req.club_a_id != m.team1_id && req.club_a_id != m.team2_id {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("club_a_id doit correspondre à l'une des équipes du match".to_string()),
            success: false,
        });
    }
    if req.club_b_id != m.team1_id && req.club_b_id != m.team2_id {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("club_b_id doit correspondre à l'une des équipes du match".to_string()),
            success: false,
        });
    }
    if req.club_a_id == req.club_b_id {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("club_a_id et club_b_id doivent être différents".to_string()),
            success: false,
        });
    }

    // Validation : 6 joueurs maximum par équipe (P-1 à P-6)
    if req.joueurs_a.len() > 6 || req.joueurs_b.len() > 6 {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Maximum 6 joueurs par équipe (P-1 à P-6)".to_string()),
            success: false,
        });
    }

    match state.db.match_sheets.upsert(*id, req).await {
        Ok(sheet) => HttpResponse::Ok().json(ApiResponse {
            data: sheet,
            message: Some("Feuille de match enregistrée".to_string()),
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
            log::error!("Failed to upsert match sheet: {:?}", e);
            db_error_response(e, "enregistrement de la feuille de match")
        }
    }
}

/// Supprime la feuille de match d'un match.
#[utoipa::path(
    delete,
    path = "/matchs/{id}/feuille",
    tag = "Feuilles de match",
    params(("id", description = "Match ID")),
    responses(
        (status = 200, description = "Feuille de match supprimée"),
        (status = 401, description = "Non authentifié"),
        (status = 403, description = "Hors périmètre"),
        (status = 404, description = "Feuille introuvable")
    )
)]
pub async fn delete_match_sheet(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> impl Responder {
    match state.db.match_sheets.delete_by_match_id(*id).await {
        Ok(true) => HttpResponse::Ok().json(ApiResponse::<()> {
            data: (),
            message: Some("Feuille de match supprimée".to_string()),
            success: true,
        }),
        Ok(false) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Feuille de match introuvable".to_string()),
            success: false,
        }),
        Err(e) => {
            log::error!("Failed to delete match sheet: {:?}", e);
            db_error_response(e, "suppression de la feuille de match")
        }
    }
}
