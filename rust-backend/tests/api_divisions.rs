//! Tests d'intégration HTTP des endpoints /divisions (skill rust-tdd).
//!
//! Le pool est "lazy" (aucune base réelle requise) : on remplace le
//! repository `divisions` par un mock en mémoire via le champ public de
//! `Database`, ce qui teste le wiring HTTP + la logique métier (validation,
//! unicité, position auto, filtre par ligue).

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE};
use palet_backend::{
    config::AppConfig,
    db::{Database, DatabaseError, DivisionRepository, LeagueRepository, UserRepository},
    handlers::division_handler,
    models::user::{RefreshToken, UserAccount},
    AppState,
};
use palet_shared::{ApiResponse, CreateDivisionRequest, Division, League, UserRole, UserStatus};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

/// Ligue de test (remplace l'ancien texte « Deux-Sèvres ») : le handler
/// vérifie son existence via `ensure_league_exists`.
fn league_id() -> Uuid {
    Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("uuid valide")
}

struct MockDivisionRepository {
    divisions: Mutex<Vec<Division>>,
}

impl MockDivisionRepository {
    fn new() -> Self {
        Self {
            divisions: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl DivisionRepository for MockDivisionRepository {
    async fn update_division(
        &self,
        _id: Uuid,
        _request: palet_shared::UpdateDivisionRequest,
    ) -> Result<Option<Division>, DatabaseError> {
        unimplemented!()
    }
    async fn create_division(
        &self,
        request: CreateDivisionRequest,
    ) -> Result<Division, DatabaseError> {
        let (name, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let league_id = request.league_id;
        let mut divisions = self.divisions.lock().unwrap();
        if divisions
            .iter()
            .any(|d| d.league_id == league_id && d.season == season && d.name == name)
        {
            return Err(DatabaseError::ValidationError(format!(
                "La division {name} existe déjà pour cette ligue (saison {season})"
            )));
        }
        let position = divisions
            .iter()
            .filter(|d| d.league_id == league_id && d.season == season)
            .map(|d| d.position)
            .max()
            .unwrap_or(0)
            + 1;
        let now = OffsetDateTime::now_utc();
        let division = Division {
            id: Uuid::new_v4(),
            name,
            league_id,
            season,
            position,
            created_at: now,
            updated_at: now,
        };
        divisions.push(division.clone());
        Ok(division)
    }

    async fn get_division(&self, id: Uuid) -> Result<Option<Division>, DatabaseError> {
        Ok(self
            .divisions
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.id == id)
            .cloned())
    }

    async fn get_divisions(&self, league_id: Option<Uuid>) -> Result<Vec<Division>, DatabaseError> {
        let mut divisions = self.divisions.lock().unwrap().clone();
        if let Some(league_id) = &league_id {
            divisions.retain(|d| &d.league_id == league_id);
        }
        divisions.sort_by(|a, b| a.position.cmp(&b.position).then(a.name.cmp(&b.name)));
        Ok(divisions)
    }

    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut divisions = self.divisions.lock().unwrap();
        let before = divisions.len();
        divisions.retain(|d| d.id != id);
        Ok(divisions.len() != before)
    }
}

/// Mock ligues : une seule ligue de test, suffisante pour
/// `ensure_league_exists`.
struct MockLeagueRepository {
    leagues: Mutex<Vec<League>>,
}

#[async_trait]
impl LeagueRepository for MockLeagueRepository {
    async fn create_league(
        &self,
        _request: palet_shared::CreateLeagueRequest,
    ) -> Result<League, DatabaseError> {
        unimplemented!()
    }
    async fn get_league(&self, id: Uuid) -> Result<Option<League>, DatabaseError> {
        Ok(self
            .leagues
            .lock()
            .unwrap()
            .iter()
            .find(|l| l.id == id)
            .cloned())
    }
    async fn get_leagues(&self) -> Result<Vec<League>, DatabaseError> {
        Ok(self.leagues.lock().unwrap().clone())
    }
    async fn update_league(
        &self,
        _id: Uuid,
        _request: palet_shared::UpdateLeagueRequest,
    ) -> Result<Option<League>, DatabaseError> {
        unimplemented!()
    }
    async fn delete_league(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
}

/// Mock users : issue #34 — les extracteurs relisent le compte en base,
/// les tokens de test utilisent donc un sub déterministe par rôle, semé ici.
struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
}

/// Sub factice mais déterministe pour un rôle (les extracteurs exigent un
/// compte existant et actif en base — issue #34).
fn sub_for(role: UserRole) -> Uuid {
    Uuid::from_u128(0x5ab5_0000_0000_0000_0000_0000_0000_0000 + role as u128)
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
}

fn test_state() -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("création du pool lazy");
    let mut db = Database::new(pool);
    db.divisions = Arc::new(MockDivisionRepository::new());
    db.leagues = Arc::new(MockLeagueRepository {
        leagues: Mutex::new(vec![League {
            id: league_id(),
            name: "Deux-Sèvres".to_string(),
            federation_id: None,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        }]),
    });
    db.users = Arc::new(MockUserRepository {
        users: Mutex::new(UserRole::ALL.iter().map(|&r| fixture_user(r)).collect()),
    });
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

macro_rules! init_app {
    () => {
        test::init_service(
            App::new().app_data(test_state()).service(
                web::scope("/divisions")
                    .route("", web::get().to(division_handler::get_divisions))
                    .route("", web::post().to(division_handler::create_division))
                    .route("/{id}", web::get().to(division_handler::get_division))
                    .route("/{id}", web::delete().to(division_handler::delete_division)),
            ),
        )
        .await
    };
}

fn claims_for(role: UserRole) -> Claims {
    Claims {
        sub: sub_for(role).to_string(),
        email: "admin@example.fr".to_string(),
        role,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + time::Duration::hours(1)).unix_timestamp(),
    }
}

fn admin_token() -> String {
    create_token(
        &AppConfig::default().jwt_secret,
        &claims_for(UserRole::Federation),
    )
    .expect("token admin")
}

/// Token d'un compte quelconque (lecture seule) : fan, joueur…
fn user_token(role: UserRole) -> String {
    create_token(&AppConfig::default().jwt_secret, &claims_for(role)).expect("token user")
}

fn user_auth(role: UserRole) -> (actix_web::http::header::HeaderName, String) {
    (
        actix_web::http::header::AUTHORIZATION,
        format!("Bearer {}", user_token(role)),
    )
}

fn admin_auth() -> (actix_web::http::header::HeaderName, String) {
    (
        actix_web::http::header::AUTHORIZATION,
        format!("Bearer {}", admin_token()),
    )
}

fn division_body(name: &str) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "league_id": league_id(),
        "season": "2026-2027"
    })
}

#[actix_web::test]
async fn get_divisions_sans_token_401() {
    let app = init_app!();

    let req = test::TestRequest::get().uri("/divisions").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn get_divisions_lecture_ouverte_a_tout_compte_connecte() {
    let app = init_app!();

    // fan et joueur : lecture OK (espace fédéral sans droits de gestion)
    for role in [UserRole::Fan, UserRole::Joueur] {
        let req = test::TestRequest::get()
            .uri("/divisions")
            .insert_header(user_auth(role))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK, "rôle {role:?}");
        let body: ApiResponse<Vec<Division>> = test::read_body_json(resp).await;
        assert!(body.success);
        assert!(body.data.is_empty());
    }
}

#[actix_web::test]
async fn create_division_returns_201_with_normalized_name_and_position() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body(" d1 "))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body: ApiResponse<Division> = test::read_body_json(resp).await;
    assert_eq!(body.data.name, "D1");
    assert_eq!(body.data.league_id, league_id());
    assert_eq!(body.data.season, "2026-2027");
    assert_eq!(body.data.position, 1);
}

#[actix_web::test]
async fn create_several_divisions_appends_positions_and_lists_them_ordered() {
    let app = init_app!();

    for name in ["D1", "D2", "D3"] {
        let req = test::TestRequest::post()
            .uri("/divisions")
            .insert_header(admin_auth())
            .set_json(division_body(name))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let req = test::TestRequest::get()
        .uri(&format!("/divisions?league_id={}", league_id()))
        .insert_header(user_auth(UserRole::Joueur))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Vec<Division>> = test::read_body_json(resp).await;
    let names: Vec<&str> = body.data.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, vec!["D1", "D2", "D3"]);
    let positions: Vec<i32> = body.data.iter().map(|d| d.position).collect();
    assert_eq!(positions, vec![1, 2, 3]);
}

#[actix_web::test]
async fn create_division_rejects_duplicate_with_400() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body("D1"))
        .to_request();
    test::call_service(&app, req).await;

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body("D1"))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: ApiResponse<()> = test::read_body_json(resp).await;
    assert!(!body.success);
}

#[actix_web::test]
async fn create_division_rejects_empty_name_with_400() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body("   "))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn league_filter_returns_only_matching_divisions() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body("D1"))
        .to_request();
    test::call_service(&app, req).await;

    // Une autre ligue (uuid inconnu) ne retourne aucune division.
    let req = test::TestRequest::get()
        .uri("/divisions?league_id=22222222-2222-2222-2222-222222222222")
        .insert_header(user_auth(UserRole::Fan))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<Vec<Division>> = test::read_body_json(resp).await;
    assert!(body.data.is_empty());

    // La ligue de test retourne la division créée.
    let req = test::TestRequest::get()
        .uri(&format!("/divisions?league_id={}", league_id()))
        .insert_header(user_auth(UserRole::Fan))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<Vec<Division>> = test::read_body_json(resp).await;
    assert_eq!(body.data.len(), 1);
}

#[actix_web::test]
async fn delete_division_returns_200_then_404_and_get_404_after_delete() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header(admin_auth())
        .set_json(division_body("D1"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    let created: ApiResponse<Division> = test::read_body_json(resp).await;
    let id = created.data.id;

    let req = test::TestRequest::get()
        .uri(&format!("/divisions/{id}"))
        .insert_header(user_auth(UserRole::Joueur))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let req = test::TestRequest::delete()
        .uri(&format!("/divisions/{id}"))
        .insert_header(admin_auth())
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<bool> = test::read_body_json(resp).await;
    assert!(body.data);

    let req = test::TestRequest::delete()
        .uri(&format!("/divisions/{id}"))
        .insert_header(admin_auth())
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let req = test::TestRequest::get()
        .uri(&format!("/divisions/{id}"))
        .insert_header(user_auth(UserRole::Joueur))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn get_division_sans_token_401_joueur_200_ou_404() {
    let app = init_app!();

    let id = Uuid::new_v4();
    let req = test::TestRequest::get()
        .uri(&format!("/divisions/{id}"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = test::TestRequest::get()
        .uri(&format!("/divisions/{id}"))
        .insert_header(user_auth(UserRole::Joueur))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn delete_division_joueur_403_sans_token_401() {
    let app = init_app!();

    let id = Uuid::new_v4();
    let req = test::TestRequest::delete()
        .uri(&format!("/divisions/{id}"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = test::TestRequest::delete()
        .uri(&format!("/divisions/{id}"))
        .insert_header(user_auth(UserRole::Joueur))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn create_division_requires_admin_token_401_then_403() {
    let app = init_app!();

    let req = test::TestRequest::post()
        .uri("/divisions")
        .set_json(division_body("D1"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let player_token = create_token(
        &AppConfig::default().jwt_secret,
        &claims_for(UserRole::Joueur),
    )
    .expect("token player");
    let req = test::TestRequest::post()
        .uri("/divisions")
        .insert_header((
            actix_web::http::header::AUTHORIZATION,
            format!("Bearer {player_token}"),
        ))
        .set_json(division_body("D1"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
