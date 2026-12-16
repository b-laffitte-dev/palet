//! Tests d'intégration HTTP du flow arbitre : start → manches → complete →
//! verify/unverify sur /matchs (skill rust-tdd).
//!
//! Pool "lazy" (pas de base réelle requise) : le repository `matches` est
//! remplacé par un mock en mémoire qui reproduit la logique métier
//! (statuts, scores cumulés, vérification réservée aux matchs terminés).

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{Database, DatabaseError, MatchRepository, UserRepository},
    handlers::{error as http_error, match_handler},
    models::user::{RefreshToken, UserAccount},
    services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE},
    AppState,
};
use palet_shared::{
    ApiResponse, CompetitionType, CreateMatchRequest, MancheScore, Match, MatchStatus, MatchWinner,
    UpdateMatchRequest, UserStatus,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

// ============================================
// MOCK MATCH REPOSITORY (logique en mémoire)
// ============================================

struct MockMatchRepository {
    matches: Mutex<Vec<Match>>,
}

impl MockMatchRepository {
    fn new() -> Self {
        Self {
            matches: Mutex::new(Vec::new()),
        }
    }

    fn push(&self, m: Match) {
        self.matches.lock().unwrap().push(m);
    }
}

fn sample_match(status: MatchStatus) -> Match {
    let now = OffsetDateTime::now_utc();
    Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: None,
        team2_score: None,
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: None,
        current_scores: None,
        status,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: now,
        time: Some("15h00".to_string()),
        location: Some("Terrain clos".to_string()),
        duration: None,
        created_at: now,
        updated_at: now,
        started_at: None,
        ended_at: None,
    }
}

#[async_trait]
impl MatchRepository for MockMatchRepository {
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, DatabaseError> {
        let now = OffsetDateTime::now_utc();
        let m = Match {
            id: Uuid::new_v4(),
            competition_id: request.competition_id,
            competition_type: request.competition_type,
            journee: request.journee,
            phase: request.phase,
            round: request.round,
            team1_id: request.team1_id,
            team2_id: request.team2_id,
            team1_score: None,
            team2_score: None,
            winner: None,
            manches: None,
            best_of: request.best_of,
            current_manche: None,
            current_scores: None,
            status: MatchStatus::Scheduled,
            verified: false,
            verified_by: None,
            verified_at: None,
            date: request.date,
            time: None,
            location: request.location,
            duration: None,
            created_at: now,
            updated_at: now,
            started_at: None,
            ended_at: None,
        };
        self.matches.lock().unwrap().push(m.clone());
        Ok(m)
    }

    async fn get_match(&self, id: Uuid) -> Result<Option<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .find(|m| m.id == id)
            .cloned())
    }

    async fn get_matches(&self) -> Result<Vec<Match>, DatabaseError> {
        Ok(self.matches.lock().unwrap().clone())
    }

    async fn get_matches_by_competition(
        &self,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.competition_id == competition_id)
            .cloned()
            .collect())
    }

    async fn get_matches_by_status(
        &self,
        status: MatchStatus,
    ) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.status == status)
            .cloned()
            .collect())
    }

    async fn update_match(
        &self,
        id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let Some(m) = ms.iter_mut().find(|m| m.id == id) else {
            return Ok(None);
        };
        if let Some(s) = request.team1_score {
            m.team1_score = Some(s);
        }
        if let Some(s) = request.team2_score {
            m.team2_score = Some(s);
        }
        if let Some(s) = request.status {
            m.status = s;
        }
        if let Some(w) = request.winner {
            m.winner = Some(w);
        }
        if let Some(v) = request.verified {
            m.verified = v;
        }
        Ok(Some(m.clone()))
    }

    async fn delete_match(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let before = ms.len();
        ms.retain(|m| m.id != id);
        Ok(ms.len() != before)
    }

    async fn start_match(&self, id: Uuid) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        if m.status != MatchStatus::Scheduled {
            return Err(DatabaseError::ValidationError(
                "Seul un match programmé peut être démarré".to_string(),
            ));
        }
        m.status = MatchStatus::InProgress;
        m.started_at = Some(OffsetDateTime::now_utc());
        Ok(m.clone())
    }

    async fn complete_match(&self, id: Uuid, winner: MatchWinner) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        if m.status != MatchStatus::InProgress {
            return Err(DatabaseError::ValidationError(
                "Seul un match en cours peut être terminé".to_string(),
            ));
        }
        m.status = MatchStatus::Completed;
        m.winner = Some(winner);
        m.ended_at = Some(OffsetDateTime::now_utc());
        Ok(m.clone())
    }

    async fn add_manche(&self, id: Uuid, manche: MancheScore) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        if m.status != MatchStatus::InProgress {
            return Err(DatabaseError::ValidationError(
                "Manche impossible hors match en cours".to_string(),
            ));
        }
        let num = manche.number;
        let mut manches = m.manches.clone().unwrap_or_default();
        if let Some(existing) = manches.iter_mut().find(|x| x.number == num) {
            *existing = manche;
        } else {
            manches.push(manche);
        }
        manches.sort_by_key(|x| x.number);
        let t1: i32 = manches.iter().map(|x| x.team1).sum();
        let t2: i32 = manches.iter().map(|x| x.team2).sum();
        m.manches = Some(manches);
        m.current_manche = Some(num);
        m.current_scores = Some(palet_shared::CurrentScores {
            team1: t1,
            team2: t2,
            manche: num,
        });
        m.team1_score = Some(t1);
        m.team2_score = Some(t2);
        Ok(m.clone())
    }

    async fn update_manche(
        &self,
        id: Uuid,
        manche_number: i32,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        let mut manches = m.manches.clone().unwrap_or_default();
        let Some(x) = manches.iter_mut().find(|x| x.number == manche_number) else {
            return Err(DatabaseError::NotFound("Manche introuvable".to_string()));
        };
        x.team1 = team1_score;
        x.team2 = team2_score;
        let t1: i32 = manches.iter().map(|x| x.team1).sum();
        let t2: i32 = manches.iter().map(|x| x.team2).sum();
        m.manches = Some(manches);
        m.team1_score = Some(t1);
        m.team2_score = Some(t2);
        Ok(m.clone())
    }

    async fn verify_match(&self, id: Uuid, verifier_id: Uuid) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        if m.status != MatchStatus::Completed {
            // même comportement que le SQL (WHERE status = 'completed' → RowNotFound)
            return Err(DatabaseError::NotFound(
                "Match introuvable ou non terminé".to_string(),
            ));
        }
        m.verified = true;
        m.verified_by = Some(verifier_id);
        m.verified_at = Some(OffsetDateTime::now_utc());
        Ok(m.clone())
    }

    async fn unverify_match(&self, id: Uuid) -> Result<Match, DatabaseError> {
        let mut ms = self.matches.lock().unwrap();
        let m = ms
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| DatabaseError::NotFound("Match introuvable".to_string()))?;
        m.verified = false;
        m.verified_by = None;
        m.verified_at = None;
        Ok(m.clone())
    }

    async fn get_matches_by_date_range(
        &self,
        start: time::OffsetDateTime,
        end: time::OffsetDateTime,
    ) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.date >= start && m.date <= end)
            .cloned()
            .collect())
    }

    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.team1_id == team_id || m.team2_id == team_id)
            .cloned()
            .collect())
    }

    async fn get_matches_by_journee(
        &self,
        journee: i32,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.journee == Some(journee) && m.competition_id == competition_id)
            .cloned()
            .collect())
    }

    async fn get_championship_matches(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        self.get_matches_by_competition(championship_id).await
    }

    async fn get_completed_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.competition_id == championship_id && m.status == MatchStatus::Completed)
            .cloned()
            .collect())
    }
}

// ============================================
// APP DE TEST
// ============================================

/// Mock users — issue #34 : les extracteurs relisent le compte en base,
/// les tokens de test utilisent un sub déterministe par rôle (sub_for).
struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
}

fn fixture_user(role: UserRole) -> UserAccount {
    let now = OffsetDateTime::now_utc();
    UserAccount {
        id: sub_for(role),
        email: format!("{role:?}-@example.fr"),
        username: None,
        password_hash: "hash".to_string(),
        first_name: "Test".to_string(),
        last_name: "User".to_string(),
        role,
        club_id: None,
        license_number: None,
        category: "senior".to_string(),
        status: UserStatus::Active,
        email_verified: true,
        last_login: None,
        created_at: now,
        updated_at: now,
    }
}

#[async_trait]
impl UserRepository for MockUserRepository {
    async fn update_user(
        &self,
        _id: Uuid,
        _changes: palet_backend::models::user::UpdateUserAccount,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn delete_user(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn create_user(
        &self,
        _n: palet_backend::models::user::NewUser,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn find_by_email(&self, _e: &str) -> Result<Option<UserAccount>, DatabaseError> {
        unimplemented!()
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<UserAccount>, DatabaseError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.id == id)
            .cloned())
    }
    async fn find_by_license(&self, _l: &str) -> Result<Option<UserAccount>, DatabaseError> {
        unimplemented!()
    }
    async fn update_last_login(&self, _id: Uuid) -> Result<(), DatabaseError> {
        Ok(())
    }
    async fn list_users(&self) -> Result<Vec<UserAccount>, DatabaseError> {
        Ok(self.users.lock().unwrap().clone())
    }
    async fn update_user_role(
        &self,
        _id: Uuid,
        _r: &UserRole,
        _c: Option<Uuid>,
        _l: Option<String>,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn update_user_status(
        &self,
        _id: Uuid,
        _s: &UserStatus,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn create_refresh_token(
        &self,
        _u: Uuid,
        _t: String,
        _e: OffsetDateTime,
    ) -> Result<RefreshToken, DatabaseError> {
        unimplemented!()
    }
    async fn find_refresh_token(&self, _t: &str) -> Result<Option<RefreshToken>, DatabaseError> {
        unimplemented!()
    }
    async fn revoke_refresh_token(&self, _t: &str) -> Result<(), DatabaseError> {
        Ok(())
    }
    async fn revoke_all_user_tokens(&self, _u: Uuid) -> Result<(), DatabaseError> {
        Ok(())
    }
    async fn delete_expired_tokens(&self, _n: OffsetDateTime) -> Result<u64, DatabaseError> {
        Ok(0)
    }
}

fn test_state(matches_repo: Arc<MockMatchRepository>) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("pool lazy");
    let mut db = Database::new(pool);
    db.matches = matches_repo;
    db.users = Arc::new(MockUserRepository {
        users: Mutex::new(UserRole::ALL.iter().map(|&r| fixture_user(r)).collect()),
    });
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

macro_rules! init_app {
    ($repo:expr) => {
        test::init_service(
            App::new()
                .app_data(test_state($repo))
                .app_data(web::PathConfig::default().error_handler(http_error::path_error_handler))
                .app_data(
                    web::QueryConfig::default().error_handler(http_error::query_error_handler),
                )
                .service(
                    web::scope("/matchs")
                        .route("", web::get().to(match_handler::get_matches))
                        .route("/{id}", web::get().to(match_handler::get_match))
                        .route("/{id}", web::put().to(match_handler::update_match))
                        .route("/{id}/start", web::post().to(match_handler::start_match))
                        .route("/{id}/manche", web::post().to(match_handler::add_manche))
                        .route(
                            "/{id}/complete",
                            web::post().to(match_handler::complete_match),
                        )
                        .route("/{id}/verify", web::post().to(match_handler::verify_match))
                        .route(
                            "/{id}/unverify",
                            web::post().to(match_handler::unverify_match),
                        )
                        .route(
                            "/status/{status}",
                            web::get().to(match_handler::get_matches_by_status),
                        ),
                ),
        )
        .await
    };
}

/// Sub déterministe par rôle — issue #34 : les extracteurs relisent le compte
/// en base, il faut un sub semé dans le mock users.
fn sub_for(role: UserRole) -> Uuid {
    Uuid::from_u128(0x6ab5_0000_0000_0000_0000_0000_0000_0000 + role as u128)
}

fn claims_for(role: UserRole, _sub: Uuid) -> Claims {
    Claims {
        sub: sub_for(role).to_string(),
        email: "officiel@example.fr".to_string(),
        role,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + time::Duration::hours(1)).unix_timestamp(),
    }
}

fn token_for(role: UserRole, sub: Uuid) -> String {
    create_token(&AppConfig::default().jwt_secret, &claims_for(role, sub)).expect("token")
}

fn auth_header(role: UserRole, sub: Uuid) -> (actix_web::http::header::HeaderName, String) {
    (
        actix_web::http::header::AUTHORIZATION,
        format!("Bearer {}", token_for(role, sub)),
    )
}

use palet_shared::UserRole;

// ============================================
// TESTS
// ============================================

#[actix_web::test]
async fn verify_requires_authentication() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::Completed);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/verify"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn verify_forbidden_for_player_role() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::Completed);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/verify"))
        .insert_header(auth_header(UserRole::Joueur, Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn official_runs_full_match_flow_then_verifies() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::Scheduled);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);
    let referee = sub_for(UserRole::Federation);
    let auth = auth_header(UserRole::Federation, referee);

    // start
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/start"))
        .insert_header(auth.clone())
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Match> = test::read_body_json(resp).await;
    assert_eq!(body.data.status, MatchStatus::InProgress);

    // trois manches (règles palet : <= 6 points par équipe et au total par manche)
    for (i, (t1, t2)) in [(5, 1), (5, 0), (3, 0)].iter().enumerate() {
        let req = test::TestRequest::post()
            .uri(&format!("/matchs/{id}/manche"))
            .insert_header(auth.clone())
            .set_json(serde_json::json!({
                "team1_score": t1,
                "team2_score": t2,
                "current_manche": i,
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK, "manche {i}");
    }
    let req = test::TestRequest::get()
        .uri(&format!("/matchs/{id}"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<Match> = test::read_body_json(resp).await;
    assert_eq!(body.data.team1_score, Some(13));
    assert_eq!(body.data.team2_score, Some(1));
    assert_eq!(body.data.manches.as_ref().map(Vec::len), Some(3));

    // complete
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/complete?winner=team1"))
        .insert_header(auth.clone())
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Match> = test::read_body_json(resp).await;
    assert_eq!(body.data.status, MatchStatus::Completed);
    assert_eq!(body.data.winner, Some(MatchWinner::Team1));

    // verify : recorded avec l'id de l'arbitre
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/verify"))
        .insert_header(auth.clone())
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Match> = test::read_body_json(resp).await;
    assert!(body.data.verified);
    assert_eq!(body.data.verified_by, Some(referee));
    assert!(body.data.verified_at.is_some());

    // unverify
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/unverify"))
        .insert_header(auth)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Match> = test::read_body_json(resp).await;
    assert!(!body.data.verified);
    assert_eq!(body.data.verified_by, None);
}

#[actix_web::test]
async fn verify_rejects_match_not_completed() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::Scheduled);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/verify"))
        .insert_header(auth_header(UserRole::Federation, Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;
    // le match existe mais n'est pas terminé : 400 (pas 404)
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn start_rejects_match_already_in_progress() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::InProgress);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/start"))
        .insert_header(auth_header(UserRole::Federation, Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

// ---------------------------------------------------------------------------
// Issue #35 : validation du cycle de vie (handlers, via mock)
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn manche_refusee_si_match_pas_en_cours_issue35() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::Scheduled);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);
    let auth = auth_header(UserRole::Federation, sub_for(UserRole::Federation));

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/manche"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"team1_score": 3, "team2_score": 2, "current_manche": 0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::BAD_REQUEST,
        "manche sur match programmé"
    );
}

#[actix_web::test]
async fn manche_refusee_si_scores_invalides_ou_numero_desynchronise_issue35() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::InProgress);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);
    let auth = auth_header(UserRole::Federation, sub_for(UserRole::Federation));

    // score négatif
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/manche"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"team1_score": -1, "team2_score": 2, "current_manche": 0}))
        .to_request();
    assert_eq!(
        test::call_service(&app, req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // score > 6 par manche (règle palet)
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/manche"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"team1_score": 7, "team2_score": 0, "current_manche": 0}))
        .to_request();
    assert_eq!(
        test::call_service(&app, req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // current_manche désynchronisé (attendu 0, reçu 5)
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/manche"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"team1_score": 3, "team2_score": 2, "current_manche": 5}))
        .to_request();
    assert_eq!(
        test::call_service(&app, req).await.status(),
        StatusCode::BAD_REQUEST
    );
}

#[actix_web::test]
async fn complete_refuse_si_cible_pas_atteinte_ou_vainqueur_incoherent_issue35() {
    let repo = Arc::new(MockMatchRepository::new());
    let mut m = sample_match(MatchStatus::InProgress);
    m.team1_score = Some(10);
    m.team2_score = Some(8);
    m.current_scores = Some(palet_shared::CurrentScores {
        team1: 10,
        team2: 8,
        manche: 2,
    });
    m.current_manche = Some(2);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);
    let auth = auth_header(UserRole::Federation, sub_for(UserRole::Federation));

    // cible (13) non atteinte -> 400
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/complete?winner=team1"))
        .insert_header(auth.clone())
        .to_request();
    assert_eq!(
        test::call_service(&app, req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // 13-8 mais winner=team2 -> 400 (incohérent)
    let repo2 = Arc::new(MockMatchRepository::new());
    let mut m2 = sample_match(MatchStatus::InProgress);
    m2.team1_score = Some(13);
    m2.team2_score = Some(8);
    m2.current_scores = Some(palet_shared::CurrentScores {
        team1: 13,
        team2: 8,
        manche: 3,
    });
    m2.current_manche = Some(3);
    let id2 = m2.id;
    repo2.push(m2);
    let app2 = init_app!(repo2);
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id2}/complete?winner=team2"))
        .insert_header(auth.clone())
        .to_request();
    assert_eq!(
        test::call_service(&app2, req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // winner=team1 -> 200
    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id2}/complete?winner=team1"))
        .insert_header(auth.clone())
        .to_request();
    assert_eq!(
        test::call_service(&app2, req).await.status(),
        StatusCode::OK
    );
}

#[actix_web::test]
async fn update_refuse_match_verifie_et_retour_arriere_depuis_completed_issue35() {
    let repo = Arc::new(MockMatchRepository::new());
    let mut m = sample_match(MatchStatus::Completed);
    m.verified = true;
    m.team1_score = Some(13);
    m.team2_score = Some(8);
    m.winner = Some(MatchWinner::Team1);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);
    let auth = auth_header(UserRole::Federation, sub_for(UserRole::Federation));

    // match vérifié : PUT interdit
    let req = test::TestRequest::put()
        .uri(&format!("/matchs/{id}"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"status": "scheduled"}))
        .to_request();
    assert_eq!(
        test::call_service(&app, req).await.status(),
        StatusCode::BAD_REQUEST
    );

    // match terminé non vérifié : pas de retour à "scheduled"
    let repo2 = Arc::new(MockMatchRepository::new());
    let mut m2 = sample_match(MatchStatus::Completed);
    m2.team1_score = Some(13);
    m2.team2_score = Some(8);
    m2.winner = Some(MatchWinner::Team1);
    let id2 = m2.id;
    repo2.push(m2);
    let app2 = init_app!(repo2);
    let req = test::TestRequest::put()
        .uri(&format!("/matchs/{id2}"))
        .insert_header(auth.clone())
        .set_json(serde_json::json!({"status": "scheduled"}))
        .to_request();
    assert_eq!(
        test::call_service(&app2, req).await.status(),
        StatusCode::BAD_REQUEST
    );
}

// ============================================
// ISSUE #36 : erreurs d'extraction path/query en JSON propre
// ============================================

#[actix_web::test]
async fn path_uuid_malforme_renvoie_400_json_sans_texte_brut() {
    let repo = Arc::new(MockMatchRepository::new());
    let app = init_app!(repo);

    let req = test::TestRequest::get()
        .uri("/matchs/pas-un-uuid")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert!(body["message"].as_str().unwrap().contains("UUID"));
}

#[actix_web::test]
async fn query_enum_invalide_renvoie_400_json_sans_texte_brut() {
    let repo = Arc::new(MockMatchRepository::new());
    let m = sample_match(MatchStatus::InProgress);
    let id = m.id;
    repo.push(m);
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/matchs/{id}/complete?winner=bidule"))
        .insert_header(auth_header(UserRole::Federation, Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert!(body["message"]
        .as_str()
        .unwrap()
        .contains("requête invalide"));
}

#[actix_web::test]
async fn erreur_row_not_found_ne_fuit_pas_vers_le_client() {
    // Le mapping global (db.rs) transforme RowNotFound en NotFound propre :
    // aucun handler ne peut plus renvoyer "no rows returned..." au client.
    let e = DatabaseError::from(sqlx::Error::RowNotFound);
    let resp = http_error::db_error_response(e, "start match");
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body = actix_web::body::to_bytes(resp.into_body()).await.unwrap();
    let texte = String::from_utf8_lossy(&body);
    assert!(!texte.contains("no rows returned"));
    assert!(texte.contains("\"success\":false"));
}

// ============================================
// ISSUE #37 : GET /matchs/status/{status} avec un statut inconnu -> 400
// (avant : fallback silencieux sur "scheduled")
// ============================================

#[actix_web::test]
async fn status_inconnu_renvoie_400_avec_valeurs_possibles() {
    let repo = Arc::new(MockMatchRepository::new());
    repo.push(sample_match(MatchStatus::Scheduled));
    let app = init_app!(repo);

    let req = test::TestRequest::get()
        .uri("/matchs/status/foobar")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    let msg = body["message"].as_str().unwrap();
    assert!(msg.contains("foobar"), "{msg}");
    assert!(msg.contains("scheduled"), "{msg}");
}

#[actix_web::test]
async fn status_connu_renvoie_200_avec_la_liste() {
    let repo = Arc::new(MockMatchRepository::new());
    repo.push(sample_match(MatchStatus::Scheduled));
    let app = init_app!(repo);

    let req = test::TestRequest::get()
        .uri("/matchs/status/scheduled")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(!body["data"].as_array().unwrap().is_empty());
}

// ============================================
// ISSUE #42 : pagination réelle sur GET /matchs (page/limit), 400 si invalide
// ============================================

#[actix_web::test]
async fn pagination_invalide_renvoie_400() {
    let repo = Arc::new(MockMatchRepository::new());
    let app = init_app!(repo);
    for uri in [
        "/matchs?page=-5",
        "/matchs?page=0",
        "/matchs?limit=0",
        "/matchs?limit=101",
        "/matchs?limit=abc",
    ] {
        let req = test::TestRequest::get().uri(uri).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST, "{uri}");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], false, "{uri}");
    }
}

#[actix_web::test]
async fn pagination_reelle_avec_metadonnees_vraies() {
    let repo = Arc::new(MockMatchRepository::new());
    for _ in 0..3 {
        repo.push(sample_match(MatchStatus::Scheduled));
    }
    let app = init_app!(repo);

    // défaut : page 1, limit 20
    let req = test::TestRequest::get().uri("/matchs").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["data"]["data"].as_array().unwrap().len(), 3);
    assert_eq!(body["data"]["pagination"]["total_items"], 3);
    assert_eq!(body["data"]["pagination"]["page_size"], 20);
    assert_eq!(body["data"]["pagination"]["total"], 1);
    assert_eq!(body["data"]["pagination"]["has_next"], false);

    // page 2, limit 1 -> 1 item, métadonnées réelles
    let req = test::TestRequest::get()
        .uri("/matchs?page=2&limit=1")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["data"]["data"].as_array().unwrap().len(), 1);
    let p = &body["data"]["pagination"];
    assert_eq!(p["current"], 2);
    assert_eq!(p["page_size"], 1);
    assert_eq!(p["total_items"], 3);
    assert_eq!(p["total"], 3);
    assert_eq!(p["has_next"], true);
    assert_eq!(p["has_previous"], true);

    // page hors bornes -> liste vide mais métadonnées cohérentes
    let req = test::TestRequest::get()
        .uri("/matchs?page=99&limit=20")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["data"]["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["data"]["pagination"]["total_items"], 3);
}
