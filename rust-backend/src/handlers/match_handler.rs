//! Match endpoint handlers for Palet Vendéen
//!
//! Handles all match-related operations with TDD approach

use actix_web::{web, HttpResponse, Responder};
use palet_shared::{
    paginate_slice, ApiResponse, CreateMatchRequest, MancheScore, Match, MatchStatus, MatchWinner,
    PaginatedResponse, PaginationParams, UpdateMatchRequest,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::handlers::error::{bad_request, db_error_response};
use crate::middleware::auth::OfficialUser;
use crate::services::palet_rules_service::{
    validate_complete, validate_create_match, validate_manche, validate_update, PaletRulesError,
};
use crate::AppState;

/// Erreur de règle métier (issue #35) -> 400 avec le message de la règle.
fn rules_error_response(e: PaletRulesError) -> HttpResponse {
    HttpResponse::BadRequest().json(ApiResponse::<()> {
        data: (),
        message: Some(e.to_string()),
        success: false,
    })
}

/// Récupère un match ou renvoie 404.
async fn require_match(state: &web::Data<AppState>, id: Uuid) -> Result<Match, Box<HttpResponse>> {
    state
        .db
        .matches
        .get_match(id)
        .await
        .map_err(|e| Box::new(db_error_response(e, "lecture du match")))
        .and_then(|m| {
            m.ok_or_else(|| {
                Box::new(HttpResponse::NotFound().json(ApiResponse::<()> {
                    data: (),
                    message: Some("Match not found".to_string()),
                    success: false,
                }))
            })
        })
}

/// Get all matches
#[utoipa::path(
    get,
    path = "/matchs",
    tag = "Matchs",
    responses(
        (status = 200, description = "List of all matches", body = PaginatedResponse<Match>),
        (status = 500, description = "Internal server error")
    )
)]

pub async fn get_matches(
    state: web::Data<AppState>,
    params: web::Query<PaginationParams>,
) -> impl Responder {
    // Issue #42 : pagination réelle (page >= 1, 1 <= limit <= 100), 400 sinon.
    let (page, limit) = match params.validated() {
        Ok(p) => p,
        Err(msg) => return bad_request(msg),
    };
    match state.db.matches.get_matches().await {
        Ok(matches) => {
            let (data, pagination) = paginate_slice(&matches, page, limit);

            HttpResponse::Ok().json(ApiResponse {
                data: PaginatedResponse { data, pagination },
                message: Some("Matchs retrieved successfully".to_string()),
                success: true,
            })
        }
        Err(e) => {
            log::error!("Failed to get matches: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get matches".to_string()),
                success: false,
            })
        }
    }
}

/// Get match by ID
#[utoipa::path(
    get,
    path = "/matchs/{id}",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    responses(
        (status = 200, description = "Match details", body = Match),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_match(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    match state.db.matches.get_match(*id).await {
        Ok(Some(match_obj)) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Match retrieved successfully".to_string()),
            success: true,
        }),
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Match not found".to_string()),
            success: false,
        }),
        Err(e) => {
            log::error!("Failed to get match: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get match".to_string()),
                success: false,
            })
        }
    }
}

/// Get matches by championship
#[utoipa::path(
    get,
    path = "/matchs/championship/{championship_id}",
    tag = "Matchs",
    params(
        ("championship_id", description = "Championship ID")
    ),
    responses(
        (status = 200, description = "List of matches by championship", body = Vec<Match>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_matches_by_championship(
    state: web::Data<AppState>,
    championship_id: web::Path<Uuid>,
) -> impl Responder {
    match state
        .db
        .matches
        .get_matches_by_championship(*championship_id)
        .await
    {
        Ok(matches) => HttpResponse::Ok().json(ApiResponse {
            data: matches,
            message: Some("Matchs retrieved successfully".to_string()),
            success: true,
        }),
        Err(e) => {
            log::error!("Failed to get matches by championship: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get matches by championship".to_string()),
                success: false,
            })
        }
    }
}

/// Get matches by tournament
#[utoipa::path(
    get,
    path = "/matchs/tournament/{tournament_id}",
    tag = "Matchs",
    params(
        ("tournament_id", description = "Tournament ID")
    ),
    responses(
        (status = 200, description = "List of matches by tournament", body = Vec<Match>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_matches_by_tournament(
    state: web::Data<AppState>,
    tournament_id: web::Path<Uuid>,
) -> impl Responder {
    match state
        .db
        .matches
        .get_matches_by_tournament(*tournament_id)
        .await
    {
        Ok(matches) => HttpResponse::Ok().json(ApiResponse {
            data: matches,
            message: Some("Matchs retrieved successfully".to_string()),
            success: true,
        }),
        Err(e) => {
            log::error!("Failed to get matches by tournament: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get matches by tournament".to_string()),
                success: false,
            })
        }
    }
}

/// Get matches by status
#[utoipa::path(
    get,
    path = "/matchs/status/{status}",
    tag = "Matchs",
    params(
        ("status", description = "Match status (scheduled, in_progress, completed, etc.)")
    ),
    responses(
        (status = 200, description = "List of matches by status", body = Vec<Match>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_matches_by_status(
    state: web::Data<AppState>,
    status: web::Path<String>,
) -> impl Responder {
    // Issue #37 : un statut inconnu doit être un 400 explicite, pas un
    // fallback silencieux sur "scheduled".
    let match_status = match status.as_str().parse::<MatchStatus>() {
        Ok(s) => s,
        Err(msg) => {
            return HttpResponse::BadRequest().json(ApiResponse::<()> {
                data: (),
                message: Some(msg),
                success: false,
            });
        }
    };

    match state.db.matches.get_matches_by_status(match_status).await {
        Ok(matches) => HttpResponse::Ok().json(ApiResponse {
            data: matches,
            message: Some("Matchs retrieved successfully".to_string()),
            success: true,
        }),
        Err(e) => {
            log::error!("Failed to get matches by status: {:?}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                data: (),
                message: Some("Failed to get matches by status".to_string()),
                success: false,
            })
        }
    }
}

/// Create a new match
#[utoipa::path(
    post,
    path = "/matchs",
    tag = "Matchs",
    request_body = CreateMatchRequest,
    responses(
        (status = 201, description = "Match created", body = Match),
        (status = 400, description = "Bad request"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    request: web::Json<CreateMatchRequest>,
) -> impl Responder {
    let request = request.into_inner();
    // Règle métier : exactement un parent (championnat OU tournoi).
    if let Err(msg) = request.validate_parent() {
        return bad_request(msg);
    }
    // Issue #35 : validation avant insertion.
    if let Err(e) = validate_create_match(request.team1_id, request.team2_id, request.best_of) {
        return rules_error_response(e);
    }
    // Vérification de l'existence du parent (championnat ou tournoi).
    if let Some(championship_id) = request.championship_id {
        match state
            .db
            .championships
            .get_championship(championship_id)
            .await
        {
            Ok(Some(_)) => {}
            Ok(None) => {
                return HttpResponse::NotFound().json(ApiResponse::<()> {
                    data: (),
                    message: Some("Championnat introuvable".to_string()),
                    success: false,
                })
            }
            Err(e) => return db_error_response(e, "lecture championnat"),
        }
    }
    if let Some(tournament_id) = request.tournament_id {
        match state.db.competitions.get_competition(tournament_id).await {
            Ok(Some(_)) => {}
            Ok(None) => {
                return HttpResponse::NotFound().json(ApiResponse::<()> {
                    data: (),
                    message: Some("Tournoi introuvable".to_string()),
                    success: false,
                })
            }
            Err(e) => return db_error_response(e, "lecture tournoi"),
        }
    }
    for team_id in [request.team1_id, request.team2_id] {
        let team = match state.db.teams.get_team(team_id).await {
            Ok(t) => t,
            Err(e) => return db_error_response(e, "lecture équipe"),
        };
        if team.is_none() {
            return HttpResponse::NotFound().json(ApiResponse::<()> {
                data: (),
                message: Some("Équipe introuvable".to_string()),
                success: false,
            });
        }
    }
    match state.db.matches.create_match(request).await {
        Ok(match_obj) => HttpResponse::Created().json(ApiResponse {
            data: match_obj,
            message: Some("Match created successfully".to_string()),
            success: true,
        }),
        Err(DatabaseError::ValidationError(msg)) => {
            HttpResponse::BadRequest().json(ApiResponse::<()> {
                data: (),
                message: Some(msg),
                success: false,
            })
        }
        Err(e) => db_error_response(e, "create match"),
    }
}

/// Update a match
#[utoipa::path(
    put,
    path = "/matchs/{id}",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    request_body = UpdateMatchRequest,
    responses(
        (status = 200, description = "Match updated", body = Match),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn update_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<UpdateMatchRequest>,
) -> impl Responder {
    let request = request.into_inner();
    // Issue #35 : un match vérifié est immutable, pas de retour arrière depuis
    // "completed", scores bornés, vainqueur cohérent.
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    if let Err(e) = validate_update(&m, &request) {
        return rules_error_response(e);
    }
    match state.db.matches.update_match(*id, request).await {
        Ok(Some(match_obj)) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Match updated successfully".to_string()),
            success: true,
        }),
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some("Match not found".to_string()),
            success: false,
        }),
        Err(e) => db_error_response(e, "update match"),
    }
}

/// Delete a match
#[utoipa::path(
    delete,
    path = "/matchs/{id}",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    responses(
        (status = 200, description = "Match deleted", body = ApiResponse<bool>),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> impl Responder {
    match state.db.matches.delete_match(*id).await {
        Ok(deleted) => {
            if deleted {
                HttpResponse::Ok().json(ApiResponse {
                    data: deleted,
                    message: Some("Match deleted successfully".to_string()),
                    success: true,
                })
            } else {
                HttpResponse::NotFound().json(ApiResponse::<()> {
                    data: (),
                    message: Some("Match not found".to_string()),
                    success: false,
                })
            }
        }
        Err(e) => db_error_response(e, "delete match"),
    }
}

/// Start a match
#[utoipa::path(
    post,
    path = "/matchs/{id}/start",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    responses(
        (status = 200, description = "Match started", body = Match),
        (status = 400, description = "Invalid operation"),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn start_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> impl Responder {
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    if m.status != MatchStatus::Scheduled {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Seul un match programmé peut être démarré".to_string()),
            success: false,
        });
    }
    match state.db.matches.start_match(*id).await {
        Ok(match_obj) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Match started successfully".to_string()),
            success: true,
        }),
        Err(e) => db_error_response(e, "start match"),
    }
}

/// Complete a match
#[utoipa::path(
    post,
    path = "/matchs/{id}/complete",
    tag = "Matchs",
    params(
        ("id", description = "Match ID"),
        ("winner", Query, description = "Vainqueur : team1, team2 ou draw")
    ),
    responses(
        (status = 200, description = "Match completed", body = Match),
        (status = 400, description = "Invalid operation"),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn complete_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    query: web::Query<CompleteMatchQuery>,
) -> impl Responder {
    // Issue #35 : la cible doit être atteinte et le vainqueur cohérent.
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    if let Err(e) = validate_complete(&m, query.winner.clone()) {
        return rules_error_response(e);
    }
    match state
        .db
        .matches
        .complete_match(*id, query.winner.clone())
        .await
    {
        Ok(match_obj) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Match completed successfully".to_string()),
            success: true,
        }),
        Err(e) => db_error_response(e, "complete match"),
    }
}

/// Add a manche to a match
#[utoipa::path(
    post,
    path = "/matchs/{id}/manche",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    request_body = AddMancheRequest,
    responses(
        (status = 200, description = "Manche added", body = Match),
        (status = 400, description = "Invalid operation"),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn add_manche(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
    request: web::Json<AddMancheRequest>,
) -> impl Responder {
    let request = request.into_inner();
    // Issue #35 : match en cours, numéro de manche = courant + 1 (calculé
    // serveur, le champ du body doit être cohérent), scores conformes aux
    // règles du palet, cible pas déjà atteinte.
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    let numero = m.current_manche.unwrap_or(0) + 1;
    if request.current_manche != numero - 1 {
        return rules_error_response(PaletRulesError::ValidationError(format!(
            "current_manche attendu : {}, reçu {}",
            numero - 1,
            request.current_manche
        )));
    }
    if let Err(e) = validate_manche(&m, request.team1_score, request.team2_score, numero) {
        return rules_error_response(e);
    }
    match state
        .db
        .matches
        .add_manche(
            *id,
            MancheScore {
                number: numero,
                team1: request.team1_score,
                team2: request.team2_score,
                winner: None,
            },
        )
        .await
    {
        Ok(match_obj) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Manche added successfully".to_string()),
            success: true,
        }),
        Err(e) => db_error_response(e, "add manche"),
    }
}

/// Verify a completed match (arbitre / commission)
#[utoipa::path(
    post,
    path = "/matchs/{id}/verify",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    responses(
        (status = 200, description = "Match verified", body = Match),
        (status = 400, description = "Invalid operation (match not completed)"),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn verify_match(
    official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> impl Responder {
    let verifier_id = match Uuid::parse_str(&official.0.sub) {
        Ok(u) => u,
        Err(_) => {
            return HttpResponse::Unauthorized().json(ApiResponse::<()> {
                data: (),
                message: Some("Claim sub invalide".to_string()),
                success: false,
            })
        }
    };
    // Issue #35 : on ne vérifie qu'un match terminé.
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    if m.status != MatchStatus::Completed {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Seul un match terminé peut être vérifié".to_string()),
            success: false,
        });
    }
    match state.db.matches.verify_match(*id, verifier_id).await {
        Ok(match_obj) => {
            // Notifications aux membres des deux équipes ayant un compte utilisateur
            notify_match_verified(&state, &match_obj).await;
            HttpResponse::Ok().json(ApiResponse {
                data: match_obj,
                message: Some("Match vérifié".to_string()),
                success: true,
            })
        }
        Err(DatabaseError::NotFound(msg)) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some(msg),
            success: false,
        }),
        Err(e) => db_error_response(e, "Vérification impossible "),
    }
}

/// Unverify a match (arbitre / commission)
#[utoipa::path(
    post,
    path = "/matchs/{id}/unverify",
    tag = "Matchs",
    params(
        ("id", description = "Match ID")
    ),
    responses(
        (status = 200, description = "Match unverified", body = Match),
        (status = 404, description = "Match not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn unverify_match(
    _official: OfficialUser,
    state: web::Data<AppState>,
    id: web::Path<Uuid>,
) -> impl Responder {
    // Issue #35 : on ne peut dé-vérifier que ce qui est vérifié.
    let m = match require_match(&state, *id).await {
        Ok(m) => m,
        Err(resp) => return *resp,
    };
    if !m.verified {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            data: (),
            message: Some("Le match n'est pas vérifié".to_string()),
            success: false,
        });
    }
    match state.db.matches.unverify_match(*id).await {
        Ok(match_obj) => HttpResponse::Ok().json(ApiResponse {
            data: match_obj,
            message: Some("Vérification annulée".to_string()),
            success: true,
        }),
        Err(DatabaseError::NotFound(msg)) => HttpResponse::NotFound().json(ApiResponse::<()> {
            data: (),
            message: Some(msg),
            success: false,
        }),
        Err(e) => db_error_response(e, "unverify match"),
    }
}

/// Notifie les membres des deux équipes d'un match vérifié qui ont un compte
/// utilisateur (relié au joueur par le numéro de licence).
async fn notify_match_verified(state: &web::Data<AppState>, m: &Match) {
    let title = "Match vérifié".to_string();
    let message = format!(
        "Le résultat du match du {} est officiel.",
        m.date
            .format(&time::macros::format_description!("[day]/[month]/[year]"))
            .unwrap_or_default()
    );
    let link = format!("/arbitrage/{}", m.id);
    for team_id in [m.team1_id, m.team2_id] {
        if let Ok(members) = state.db.teams.get_team_members(team_id).await {
            for member in members {
                if let Ok(Some(user)) = state
                    .db
                    .users
                    .find_by_license(&member.player.license_number)
                    .await
                {
                    let _ = state
                        .db
                        .notifications
                        .create(user.id, "match_verifie", &title, &message, Some(&link))
                        .await;
                }
            }
        }
    }
}

// ============================================
// REQUEST/RESPONSE TYPES
// ============================================

/// Query params of POST /matchs/{id}/complete
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CompleteMatchQuery {
    pub winner: MatchWinner,
}

/// Request to add a manche
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AddMancheRequest {
    pub team1_score: i32,
    pub team2_score: i32,
    pub current_manche: i32,
}
