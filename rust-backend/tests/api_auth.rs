//! Tests d'intégration HTTP des endpoints /auth + protection RBAC des routes
//! d'écriture (skill rust-tdd). Pool "lazy" : pas de base réelle requise, le
//! repository `users` est remplacé par un mock en mémoire.

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{Database, DatabaseError, DivisionRepository, LeagueRepository, UserRepository},
    handlers::{auth_handler, division_handler},
    models::user::{NewUser, RefreshToken, UserAccount},
    services::auth_service::{create_token, validate_token, Claims, ACCESS_TOKEN_TYPE},
    AppState,
};
use palet_shared::{
    ApiResponse, AuthResponse, CreateDivisionRequest, Division, League, UserProfile, UserRole,
    UserStatus,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

// ============================================
// MOCKS
// ============================================

struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
    tokens: Mutex<Vec<RefreshToken>>,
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
    async fn find_by_license(&self, license: &str) -> Result<Option<UserAccount>, DatabaseError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.license_number.as_deref() == Some(license))
            .cloned())
    }

    async fn create_user(&self, new_user: NewUser) -> Result<UserAccount, DatabaseError> {
        let NewUser {
            email,
            password_hash,
            first_name,
            last_name,
            role,
            club_id,
            license_number,
            status,
        } = new_user;
        if self.users.lock().unwrap().iter().any(|u| u.email == email) {
            return Err(DatabaseError::ValidationError(format!(
                "Un compte existe déjà pour {email}"
            )));
        }
        let now = OffsetDateTime::now_utc();
        let user = UserAccount {
            id: Uuid::new_v4(),
            email,
            username: None,
            password_hash,
            first_name,
            last_name,
            role,
            club_id,
            license_number,
            category: "senior".to_string(),
            status,
            email_verified: false,
            last_login: None,
            created_at: now,
            updated_at: now,
        };
        self.users.lock().unwrap().push(user.clone());
        Ok(user)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<UserAccount>, DatabaseError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.email == email)
            .cloned())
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

    async fn update_last_login(&self, id: Uuid) -> Result<(), DatabaseError> {
        let mut users = self.users.lock().unwrap();
        if let Some(u) = users.iter_mut().find(|u| u.id == id) {
            u.last_login = Some(OffsetDateTime::now_utc());
        }
        Ok(())
    }

    async fn list_users(&self) -> Result<Vec<UserAccount>, DatabaseError> {
        Ok(self.users.lock().unwrap().clone())
    }

    async fn update_user_role(
        &self,
        id: Uuid,
        role: &UserRole,
        club_id: Option<Uuid>,
        license_number: Option<String>,
    ) -> Result<UserAccount, DatabaseError> {
        let mut users = self.users.lock().unwrap();
        let user = users
            .iter_mut()
            .find(|u| u.id == id)
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))?;
        user.role = *role;
        user.club_id = club_id;
        if let Some(l) = license_number {
            user.license_number = Some(l);
        }
        Ok(user.clone())
    }

    async fn update_user_status(
        &self,
        id: Uuid,
        status: &UserStatus,
    ) -> Result<UserAccount, DatabaseError> {
        let mut users = self.users.lock().unwrap();
        let user = users
            .iter_mut()
            .find(|u| u.id == id)
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))?;
        user.status = *status;
        Ok(user.clone())
    }

    async fn create_refresh_token(
        &self,
        user_id: Uuid,
        token: String,
        expires_at: OffsetDateTime,
    ) -> Result<RefreshToken, DatabaseError> {
        let rt = RefreshToken {
            id: Uuid::new_v4(),
            user_id,
            token,
            expires_at,
            revoked_at: None,
            created_at: OffsetDateTime::now_utc(),
        };
        self.tokens.lock().unwrap().push(rt.clone());
        Ok(rt)
    }

    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, DatabaseError> {
        Ok(self
            .tokens
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.token == token)
            .cloned())
    }

    async fn revoke_refresh_token(&self, token: &str) -> Result<(), DatabaseError> {
        let mut tokens = self.tokens.lock().unwrap();
        if let Some(t) = tokens.iter_mut().find(|t| t.token == token) {
            t.revoked_at = Some(OffsetDateTime::now_utc());
        }
        Ok(())
    }

    async fn revoke_all_user_tokens(&self, _user_id: Uuid) -> Result<(), DatabaseError> {
        Ok(())
    }
}

struct MockDivisionRepository {
    divisions: Mutex<Vec<Division>>,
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
        let now = OffsetDateTime::now_utc();
        let division = Division {
            id: Uuid::new_v4(),
            name,
            league_id: request.league_id,
            season,
            position: 1,
            created_at: now,
            updated_at: now,
        };
        self.divisions.lock().unwrap().push(division.clone());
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

    async fn get_divisions(
        &self,
        _league_id: Option<Uuid>,
    ) -> Result<Vec<Division>, DatabaseError> {
        Ok(self.divisions.lock().unwrap().clone())
    }
    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut divisions = self.divisions.lock().unwrap();
        let before = divisions.len();
        divisions.retain(|d| d.id != id);
        Ok(divisions.len() != before)
    }
}

/// Ligue de test (le handler de création de division vérifie son existence).
fn test_league_id() -> Uuid {
    Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("uuid valide")
}

struct MockLeagueRepository;

#[async_trait]
impl LeagueRepository for MockLeagueRepository {
    async fn create_league(
        &self,
        _request: palet_shared::CreateLeagueRequest,
    ) -> Result<League, DatabaseError> {
        unimplemented!()
    }
    async fn get_league(&self, id: Uuid) -> Result<Option<League>, DatabaseError> {
        if id == test_league_id() {
            let now = OffsetDateTime::now_utc();
            Ok(Some(League {
                id,
                name: "Deux-Sèvres".to_string(),
                federation_id: None,
                created_at: now,
                updated_at: now,
            }))
        } else {
            Ok(None)
        }
    }
    async fn get_leagues(&self) -> Result<Vec<League>, DatabaseError> {
        Ok(Vec::new())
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

// ============================================
// APP DE TEST
// ============================================

fn test_state() -> web::Data<AppState> {
    test_state_with(Vec::new())
}

fn test_state_with(users: Vec<UserAccount>) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("création du pool lazy");
    let mut db = Database::new(pool);
    db.users = Arc::new(MockUserRepository {
        users: Mutex::new(users),
        tokens: Mutex::new(Vec::new()),
    });
    db.divisions = Arc::new(MockDivisionRepository {
        divisions: Mutex::new(Vec::new()),
    });
    db.leagues = Arc::new(MockLeagueRepository);
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

/// Compte actif en mock + son access token (sub réel) — issue #34 : les
/// extracteurs relisent le compte en base, il faut un sub qui existe.
fn user_and_token(role: UserRole) -> (UserAccount, String) {
    let now = OffsetDateTime::now_utc();
    let user = UserAccount {
        id: Uuid::new_v4(),
        email: format!("{}-{role:?}-@example.fr", Uuid::new_v4().simple()),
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
    };
    let token = create_token(
        &AppConfig::default().jwt_secret,
        &Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            role,
            club_id: None,
            token_type: ACCESS_TOKEN_TYPE.to_string(),
            iat: now.unix_timestamp(),
            exp: (now + Duration::hours(1)).unix_timestamp(),
        },
    )
    .expect("token");
    (user, token)
}

macro_rules! init_app {
    () => {
        init_app!(test_state())
    };
    ($state:expr) => {
        test::init_service(
            App::new()
                .app_data($state)
                .service(
                    web::scope("/auth")
                        .route("/register", web::post().to(auth_handler::register))
                        .route("/login", web::post().to(auth_handler::login))
                        .route("/refresh", web::post().to(auth_handler::refresh))
                        .route("/me", web::get().to(auth_handler::me))
                        .route("/logout", web::post().to(auth_handler::logout)),
                )
                .service(
                    web::scope("/divisions")
                        .route("", web::post().to(division_handler::create_division)),
                ),
        )
        .await
    };
}

macro_rules! post_json {
    ($app:expr, $uri:expr, $body:expr, $token:expr) => {{
        let mut req = test::TestRequest::post().uri($uri).set_json($body);
        if let Some(token) = $token {
            req = req.insert_header(("Authorization", format!("Bearer {token}")));
        }
        test::call_service($app, req.to_request()).await
    }};
}

fn register_body() -> serde_json::Value {
    serde_json::json!({
        "email": "jean.dupont@example.fr",
        "password": "motdepasse-solide",
        "first_name": "Jean",
        "last_name": "Dupont",
        "club_id": null,
        "license_number": "79-00001"
    })
}

// ============================================
// TESTS
// ============================================

#[actix_web::test]
async fn register_returns_201_with_tokens_and_profile() {
    let app = init_app!();

    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    assert!(body.success);
    assert_eq!(body.data.user.email, "jean.dupont@example.fr");
    // Un compte auto-inscrit démarre fan (le rôle joueur est attribué via l'admin RBAC).
    assert_eq!(body.data.user.role, UserRole::Fan);
    assert!(!body.data.token.access_token.is_empty());
    assert!(!body.data.token.refresh_token.is_empty());
    assert_eq!(body.data.token.token_type, "Bearer");
}

#[actix_web::test]
async fn register_ignore_club_id_et_license_forces_issue33() {
    // Régression issue #33 : un club_id / license_number envoyé à
    // l'inscription ne doit JAMAIS être stocké ni mis dans le JWT
    // (sinon IDOR sur le périmètre club via check_club_scope).
    let app = init_app!();
    let mut body = register_body();
    let club_id = Uuid::new_v4();
    body["club_id"] = serde_json::json!(club_id.to_string());
    body["license_number"] = serde_json::json!("79-99999");
    let resp = post_json!(&app, "/auth/register", body, None::<String>);
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    assert_eq!(
        body.data.user.club_id, None,
        "club_id forgé doit être ignoré"
    );
    assert_eq!(body.data.user.license_number, None);
    let claims = validate_token(
        &AppConfig::default().jwt_secret,
        &body.data.token.access_token,
        ACCESS_TOKEN_TYPE,
    )
    .expect("claims du token");
    assert_eq!(
        claims.club_id, None,
        "le JWT ne doit pas contenir le club_id forgé"
    );
}

#[actix_web::test]
async fn register_rejects_invalid_email_with_400() {
    let app = init_app!();

    let mut body = register_body();
    body["email"] = serde_json::json!("pas-un-email");
    let resp = post_json!(&app, "/auth/register", body, None::<String>);
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn register_conflict_on_duplicate_email_with_409() {
    let app = init_app!();

    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    assert_eq!(resp.status(), StatusCode::CREATED);
    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[actix_web::test]
async fn login_returns_200_then_401_on_wrong_password_or_unknown_email() {
    let app = init_app!();
    post_json!(&app, "/auth/register", register_body(), None::<String>);

    let ok = serde_json::json!({
        "email": "jean.dupont@example.fr",
        "password": "motdepasse-solide"
    });
    let resp = post_json!(&app, "/auth/login", ok, None::<String>);
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    assert_eq!(body.data.user.first_name, "Jean");

    let ko = serde_json::json!({
        "email": "jean.dupont@example.fr",
        "password": "mauvais-mot-de-passe"
    });
    let resp = post_json!(&app, "/auth/login", ko, None::<String>);
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let unknown = serde_json::json!({
        "email": "inconnu@example.fr",
        "password": "motdepasse-solide"
    });
    let resp = post_json!(&app, "/auth/login", unknown, None::<String>);
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn me_returns_profile_with_access_token_401_without_or_with_refresh_token() {
    let app = init_app!();
    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    let registered: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    let access = registered.data.token.access_token.clone();
    let refresh = registered.data.token.refresh_token.clone();

    let req = test::TestRequest::get()
        .uri("/auth/me")
        .insert_header(("Authorization", format!("Bearer {access}")))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<UserProfile> = test::read_body_json(resp).await;
    assert_eq!(body.data.email, "jean.dupont@example.fr");

    let req = test::TestRequest::get().uri("/auth/me").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = test::TestRequest::get()
        .uri("/auth/me")
        .insert_header(("Authorization", format!("Bearer {refresh}")))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn refresh_rotates_tokens_and_rejects_reuse_of_old_token() {
    let app = init_app!();
    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    let registered: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    let old_refresh = registered.data.token.refresh_token;

    let resp = post_json!(
        &app,
        "/auth/refresh",
        serde_json::json!({ "refresh_token": old_refresh }),
        None::<String>
    );
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    assert!(!body.data.token.refresh_token.is_empty());

    let resp = post_json!(
        &app,
        "/auth/refresh",
        serde_json::json!({ "refresh_token": old_refresh }),
        None::<String>
    );
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn logout_revokes_refresh_token() {
    let app = init_app!();
    let resp = post_json!(&app, "/auth/register", register_body(), None::<String>);
    let registered: ApiResponse<AuthResponse> = test::read_body_json(resp).await;
    let access = registered.data.token.access_token;
    let refresh = registered.data.token.refresh_token;

    let resp = post_json!(
        &app,
        "/auth/logout",
        serde_json::json!({ "refresh_token": refresh }),
        Some(access)
    );
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = post_json!(
        &app,
        "/auth/refresh",
        serde_json::json!({ "refresh_token": refresh }),
        None::<String>
    );
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn protected_write_requires_admin_role() {
    let (joueur, joueur_token) = user_and_token(UserRole::Joueur);
    let (fed, fed_token) = user_and_token(UserRole::Federation);
    let app = init_app!(test_state_with(vec![joueur, fed]));
    let body = serde_json::json!({
        "name": "D1",
        "league_id": test_league_id(),
        "season": "2026-2027"
    });

    let resp = post_json!(&app, "/divisions", body.clone(), None::<String>);
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let resp = post_json!(&app, "/divisions", body.clone(), Some(joueur_token));
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let resp = post_json!(&app, "/divisions", body, Some(fed_token));
    assert_eq!(resp.status(), StatusCode::CREATED);
}
