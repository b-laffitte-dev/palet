//! Réponses d'erreur uniformes : mapping propre des erreurs repository vers
//! HTTP (sans jamais exposer le détail interne SQLx au client) et erreurs
//! d'extraction path/query en JSON `ApiResponse` (issue #36).

use actix_web::{
    error::{InternalError, PathError, QueryPayloadError},
    Error, HttpRequest, HttpResponse,
};
use palet_shared::ApiResponse;

use crate::db::DatabaseError;

/// Mappe une erreur repository vers une réponse HTTP propre :
/// NotFound -> 404, ValidationError -> 400 (message métier), sinon 500
/// générique (le détail part uniquement dans les logs).
pub fn db_error_response(e: DatabaseError, action: &str) -> HttpResponse {
    match e {
        DatabaseError::NotFound(m) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some(m),
            success: false,
        }),
        DatabaseError::ValidationError(m) => HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some(m),
            success: false,
        }),
        DatabaseError::Conflict(m) => HttpResponse::Conflict().json(ApiResponse::<()> {
            data: (),
            message: Some(m),
            success: false,
        }),
        other => {
            log::error!("{action}: {other:?}");
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some(format!("{action} : erreur interne")),
                success: false,
            })
        }
    }
}

/// 400 JSON `ApiResponse` avec un message métier (validation des query params).
pub fn bad_request(msg: String) -> HttpResponse {
    HttpResponse::BadRequest().json(ApiResponse::<()> {
        data: (),
        message: Some(msg),
        success: false,
    })
}

/// Erreur d'extraction d'un paramètre de chemin (ex. UUID malformé) -> 400
/// JSON au lieu du texte brut par défaut d'Actix.
pub fn path_error_handler(err: PathError, _req: &HttpRequest) -> Error {
    log::warn!("path extract error: {err}");
    InternalError::from_response(
        err,
        HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Paramètre de chemin invalide (UUID attendu)".to_string()),
            success: false,
        }),
    )
    .into()
}

/// Erreur d'extraction d'un paramètre de query (ex. enum invalide) -> 400
/// JSON au lieu du texte brut par défaut d'Actix.
pub fn query_error_handler(err: QueryPayloadError, _req: &HttpRequest) -> Error {
    log::warn!("query extract error: {err}");
    InternalError::from_response(
        err,
        HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Paramètre de requête invalide".to_string()),
            success: false,
        }),
    )
    .into()
}

#[cfg(test)]
mod tests;
