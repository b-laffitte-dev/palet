//! Tests d'intégration HTTP du mapping `DatabaseError` -> réponse HTTP sur
//! les handlers `competition`, `news` et `player` : alignement sur le helper
//! canonique `handlers::error::db_error_response` (qui faisait jusqu'ici
//! chacun un clone local du mapping).
//!
//! Comportement cible (référence : `handlers::error::db_error_response`) :
//! - `Conflict` -> **409** avec le message métier (avant : 500 « Erreur
//!   interne » sur ces handlers) ;
//! - erreur interne -> **500** au format uniforme « {action} : erreur
//!   interne », sans jamais fuiter le détail SQLx au client ;
//! - `NotFound` -> 404 et `ValidationError` -> 400 avec le message métier,
//!   **inchangés** (tests de non-régression ci-dessous).
//!
//! Pool « lazy », repositories remplacés par des mocks en mémoire avec
//! injection d'erreur (même pattern que `api_team_members.rs`).

use actix_http::Request;
use actix_web::dev::{Service, ServiceResponse};
use actix_web::{http::header, http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{
        CompetitionRepository, Database, DatabaseError, NewsRepository, PlayerRepository,
        UserRepository,
    },
    handlers::{competition_handler, news_handler, player_handler},
    models::user::{NewUser, RefreshToken, UpdateUserAccount, UserAccount},
    services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE},
    AppState,
};
use palet_shared::*;
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

// ============================================
// MOCKS (injection d'erreur consommée au 1er appel)
// ============================================

/// Sub déterministe du compte super admin de test : le token forgé et le
/// mock users doivent désigner le même compte (issue #34, relecture en base).
fn superadmin_sub() -> Uuid {
    Uuid::from_u128(0x5A17_0000_0000_0000_0000_0000_0000_0001)
}

fn fixture_superadmin() -> UserAccount {
    let now = OffsetDateTime::now_utc();
    UserAccount {
        id: superadmin_sub(),
        email: "superadmin@example.fr".to_string(),
        username: None,
        password_hash: "hash".to_string(),
        first_name: "Test".to_string(),
        last_name: "Admin".to_string(),
        role: UserRole::SuperAdmin,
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

struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
}

impl MockUserRepository {
    fn with_superadmin() -> Self {
        Self {
            users: Mutex::new(vec![fixture_superadmin()]),
        }
    }
}

#[async_trait]
impl UserRepository for MockUserRepository {
    async fn create_user(&self, _n: NewUser) -> Result<UserAccount, DatabaseError> {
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
        unimplemented!()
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
    async fn update_user(
        &self,
        _id: Uuid,
        _changes: UpdateUserAccount,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn delete_user(&self, _id: Uuid) -> Result<bool, DatabaseError> {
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

/// Mock competitions : `create_error` / `list_error` sont consommés au
/// premier appel (pattern `delete_error` de `tests/common/mod.rs`).
#[derive(Default)]
struct MockCompetitionRepository {
    create_error: Mutex<Option<DatabaseError>>,
    list_error: Mutex<Option<DatabaseError>>,
}

impl MockCompetitionRepository {
    fn avec_erreur_creation(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(Some(e)),
            list_error: Mutex::new(None),
        }
    }

    fn avec_erreur_lecture(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(None),
            list_error: Mutex::new(Some(e)),
        }
    }
}

#[async_trait]
impl CompetitionRepository for MockCompetitionRepository {
    async fn create_competition(
        &self,
        _request: CreateCompetitionRequest,
    ) -> Result<CompetitionEvent, DatabaseError> {
        if let Some(e) = self.create_error.lock().unwrap().take() {
            return Err(e);
        }
        unimplemented!("chemin nominal hors périmètre de ces tests")
    }
    async fn get_competition(&self, _id: Uuid) -> Result<Option<CompetitionEvent>, DatabaseError> {
        Ok(None)
    }
    async fn get_competitions(
        &self,
        _competition_type: Option<CompetitionType>,
        _status: Option<CompetitionStatus>,
        _season: Option<String>,
    ) -> Result<Vec<CompetitionEvent>, DatabaseError> {
        if let Some(e) = self.list_error.lock().unwrap().take() {
            return Err(e);
        }
        Ok(Vec::new())
    }
    async fn update_competition(
        &self,
        _id: Uuid,
        _request: UpdateCompetitionRequest,
    ) -> Result<Option<CompetitionEvent>, DatabaseError> {
        unimplemented!()
    }
    async fn delete_competition(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn register_team(
        &self,
        _competition_id: Uuid,
        _team_id: Uuid,
        _registered_by: Uuid,
    ) -> Result<Registration, DatabaseError> {
        unimplemented!()
    }
    async fn get_registrations(
        &self,
        _competition_id: Uuid,
    ) -> Result<Vec<Registration>, DatabaseError> {
        unimplemented!()
    }
    async fn get_confirmed_team_ids(
        &self,
        _competition_id: Uuid,
    ) -> Result<Vec<Uuid>, DatabaseError> {
        unimplemented!()
    }
    async fn confirm_registration(
        &self,
        _competition_id: Uuid,
        _team_id: Uuid,
        _confirmed_by: Uuid,
    ) -> Result<Option<Registration>, DatabaseError> {
        unimplemented!()
    }
    async fn count_registrations(&self, _competition_id: Uuid) -> Result<i32, DatabaseError> {
        unimplemented!()
    }
}

/// Mock news : mêmes points d'injection que le mock competitions.
#[derive(Default)]
struct MockNewsRepository {
    create_error: Mutex<Option<DatabaseError>>,
    list_error: Mutex<Option<DatabaseError>>,
}

impl MockNewsRepository {
    fn avec_erreur_creation(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(Some(e)),
            list_error: Mutex::new(None),
        }
    }

    fn avec_erreur_lecture(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(None),
            list_error: Mutex::new(Some(e)),
        }
    }
}

#[async_trait]
impl NewsRepository for MockNewsRepository {
    async fn create_article(
        &self,
        _request: CreateNewsRequest,
        _author_id: Uuid,
    ) -> Result<NewsArticle, DatabaseError> {
        if let Some(e) = self.create_error.lock().unwrap().take() {
            return Err(e);
        }
        unimplemented!("chemin nominal hors périmètre de ces tests")
    }
    async fn get_article(&self, _id: Uuid) -> Result<Option<NewsArticle>, DatabaseError> {
        Ok(None)
    }
    async fn get_article_by_slug(&self, _slug: &str) -> Result<Option<NewsArticle>, DatabaseError> {
        unimplemented!()
    }
    async fn get_published_articles(
        &self,
        _category: Option<String>,
        _query: Option<String>,
    ) -> Result<Vec<NewsArticle>, DatabaseError> {
        if let Some(e) = self.list_error.lock().unwrap().take() {
            return Err(e);
        }
        Ok(Vec::new())
    }
    async fn get_all_articles(&self) -> Result<Vec<NewsArticle>, DatabaseError> {
        unimplemented!()
    }
    async fn update_article(
        &self,
        _id: Uuid,
        _request: UpdateNewsRequest,
    ) -> Result<Option<NewsArticle>, DatabaseError> {
        unimplemented!()
    }
    async fn delete_article(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
}

/// Mock players : mêmes points d'injection que le mock competitions.
#[derive(Default)]
struct MockPlayerRepository {
    create_error: Mutex<Option<DatabaseError>>,
    list_error: Mutex<Option<DatabaseError>>,
}

impl MockPlayerRepository {
    fn avec_erreur_creation(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(Some(e)),
            list_error: Mutex::new(None),
        }
    }

    fn avec_erreur_lecture(e: DatabaseError) -> Self {
        Self {
            create_error: Mutex::new(None),
            list_error: Mutex::new(Some(e)),
        }
    }
}

#[async_trait]
impl PlayerRepository for MockPlayerRepository {
    async fn create_player(&self, _request: CreatePlayerRequest) -> Result<Player, DatabaseError> {
        if let Some(e) = self.create_error.lock().unwrap().take() {
            return Err(e);
        }
        unimplemented!("chemin nominal hors périmètre de ces tests")
    }
    async fn get_player(&self, _player_id: Uuid) -> Result<Option<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn get_players(&self) -> Result<Vec<Player>, DatabaseError> {
        if let Some(e) = self.list_error.lock().unwrap().take() {
            return Err(e);
        }
        Ok(Vec::new())
    }
    async fn update_player(
        &self,
        _player_id: Uuid,
        _request: CreatePlayerRequest,
    ) -> Result<Option<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn delete_player(&self, _player_id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn get_players_by_club(&self, _club_id: Uuid) -> Result<Vec<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn get_players_by_category(
        &self,
        _category: String,
    ) -> Result<Vec<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn get_players_by_status(
        &self,
        _status: PlayerStatus,
    ) -> Result<Vec<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn get_players_by_license_status(
        &self,
        _status: LicenseStatus,
    ) -> Result<Vec<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn search_players(&self, _query: String) -> Result<Vec<Player>, DatabaseError> {
        unimplemented!()
    }
    async fn find_by_license(&self, _license: &str) -> Result<Option<Player>, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// HARNESS
// ============================================

fn test_state(
    competitions: Arc<MockCompetitionRepository>,
    news: Arc<MockNewsRepository>,
    players: Arc<MockPlayerRepository>,
) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://localhost:5432/palet_test")
        .expect("pool lazy");
    let mut db = Database::new(pool);
    db.users = Arc::new(MockUserRepository::with_superadmin());
    db.competitions = competitions;
    db.news = news;
    db.players = players;
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

/// En-tête Authorization forgé pour le super admin de test.
fn admin_auth() -> (header::HeaderName, String) {
    let now = OffsetDateTime::now_utc();
    let claims = Claims {
        sub: superadmin_sub().to_string(),
        email: "superadmin@example.fr".to_string(),
        role: UserRole::SuperAdmin,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: now.unix_timestamp(),
        exp: (now + Duration::hours(1)).unix_timestamp(),
    };
    let token = create_token(&AppConfig::default().jwt_secret, &claims).expect("token");
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

/// Monte l'app de test avec les seules routes nécessaires aux scénarios.
async fn build_app(
    competitions: Arc<MockCompetitionRepository>,
    news: Arc<MockNewsRepository>,
    players: Arc<MockPlayerRepository>,
) -> impl Service<Request, Response = ServiceResponse<actix_web::body::BoxBody>, Error = actix_web::Error>
{
    test::init_service(
        App::new()
            .app_data(test_state(competitions, news, players))
            .service(
                web::scope("/competitions")
                    .route("", web::get().to(competition_handler::get_competitions))
                    .route("", web::post().to(competition_handler::create_competition))
                    .route("/{id}", web::get().to(competition_handler::get_competition)),
            )
            .service(
                web::scope("/actualites")
                    .route("", web::get().to(news_handler::get_actualites))
                    .route("", web::post().to(news_handler::create_actualite))
                    .route("/{id}", web::get().to(news_handler::get_actualite)),
            )
            .service(
                web::scope("/joueurs")
                    .route("", web::get().to(player_handler::get_players))
                    .route("", web::post().to(player_handler::create_player)),
            ),
    )
    .await
}

fn competition_body() -> serde_json::Value {
    serde_json::json!({
        "name": "Open de Niort 2026",
        "code": "OPEN-NIORT-2026",
        "competition_type": "tournament",
        "category": "doublette",
        "material": "fonte",
        "season": "2026-2027",
        "description": "Open annuel en doublette fonte",
        "location": "Salle des fêtes de Niort",
        "format": "round_robin",
        "max_teams": 16,
        "fee": 10.0,
        "is_public": true,
        "organizer_id": superadmin_sub()
    })
}

fn news_body() -> serde_json::Value {
    serde_json::json!({
        "title": "Lancement de la saison 2026-2027",
        "content": "La saison démarre avec 26 clubs inscrits.",
        "published": true
    })
}

fn player_body(club_id: Uuid) -> serde_json::Value {
    serde_json::json!({
        "first_name": "Jean",
        "last_name": "Dupont",
        "email": "jean.dupont@example.fr",
        "birth_date": "1996-05-10T00:00:00Z",
        "nationality": "Française",
        "dominant_hand": "right",
        "category": "senior",
        "club_id": club_id,
        "license_number": "79-00042",
        "license_date": "2026-09-01T00:00:00Z"
    })
}

// ============================================
// TESTS — Conflict -> 409 + message métier
// (RED tant que les handlers ont leur clone local : 500)
// ============================================

#[actix_web::test]
async fn conflit_creation_competition_renvoie_409_avec_message_metier() {
    // Arrange : le repository renvoie un Conflict métier (ex. unicité du nom).
    let competitions = Arc::new(MockCompetitionRepository::avec_erreur_creation(
        DatabaseError::Conflict("Une compétition porte déjà ce nom".to_string()),
    ));
    let app = build_app(
        competitions,
        Arc::new(MockNewsRepository::default()),
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act
    let req = test::TestRequest::post()
        .uri("/competitions")
        .insert_header(admin_auth())
        .set_json(competition_body())
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : comme le helper canonique, 409 + message métier (avant : 500).
    assert_eq!(resp.status(), StatusCode::CONFLICT);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(
        body["message"].as_str().unwrap(),
        "Une compétition porte déjà ce nom"
    );
}

#[actix_web::test]
async fn conflit_creation_actualite_renvoie_409_avec_message_metier() {
    // Arrange : le repository renvoie un Conflict métier (ex. unicité du slug).
    let news = Arc::new(MockNewsRepository::avec_erreur_creation(
        DatabaseError::Conflict("Un article avec ce slug existe déjà".to_string()),
    ));
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        news,
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act
    let req = test::TestRequest::post()
        .uri("/actualites")
        .insert_header(admin_auth())
        .set_json(news_body())
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 409 + message métier (avant : 500).
    assert_eq!(resp.status(), StatusCode::CONFLICT);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(
        body["message"].as_str().unwrap(),
        "Un article avec ce slug existe déjà"
    );
}

#[actix_web::test]
async fn conflit_creation_joueur_renvoie_409_avec_message_metier() {
    // Arrange : le repository renvoie un Conflict métier (ex. licence déjà prise).
    let players = Arc::new(MockPlayerRepository::avec_erreur_creation(
        DatabaseError::Conflict("Ce joueur est déjà licencié dans ce club".to_string()),
    ));
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        Arc::new(MockNewsRepository::default()),
        players,
    )
    .await;

    // Act
    let req = test::TestRequest::post()
        .uri("/joueurs")
        .insert_header(admin_auth())
        .set_json(player_body(Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 409 + message métier (avant : 500).
    assert_eq!(resp.status(), StatusCode::CONFLICT);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(
        body["message"].as_str().unwrap(),
        "Ce joueur est déjà licencié dans ce club"
    );
}

// ============================================
// TESTS — 500 au format uniforme « {action} : erreur interne »
// (RED sur le message tant que les clones renvoient « Erreur interne »)
// ============================================

#[actix_web::test]
async fn erreur_lecture_competitions_renvoie_500_au_format_uniforme() {
    // Arrange : erreur interne côté repository (détail SQLx à ne pas fuiter).
    let competitions = Arc::new(MockCompetitionRepository::avec_erreur_lecture(
        DatabaseError::QueryError("Query error: connection reset by peer".to_string()),
    ));
    let app = build_app(
        competitions,
        Arc::new(MockNewsRepository::default()),
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act (route publique, sans token)
    let req = test::TestRequest::get().uri("/competitions").to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 500 au format canonique, sans fuite du détail interne.
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    let message = body["message"].as_str().unwrap();
    assert_eq!(message, "lecture des compétitions : erreur interne");
    assert!(
        !message.contains("connection reset"),
        "fuite SQLx : {message}"
    );
    assert!(!message.contains("Query error"), "fuite SQLx : {message}");
}

#[actix_web::test]
async fn erreur_lecture_actualites_renvoie_500_au_format_uniforme() {
    // Arrange
    let news = Arc::new(MockNewsRepository::avec_erreur_lecture(
        DatabaseError::QueryError("Query error: connection reset by peer".to_string()),
    ));
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        news,
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act (route publique, sans token)
    let req = test::TestRequest::get().uri("/actualites").to_request();
    let resp = test::call_service(&app, req).await;

    // Assert
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    let message = body["message"].as_str().unwrap();
    assert_eq!(message, "lecture des actualités : erreur interne");
    assert!(
        !message.contains("connection reset"),
        "fuite SQLx : {message}"
    );
}

#[actix_web::test]
async fn erreur_lecture_joueurs_renvoie_500_au_format_uniforme() {
    // Arrange
    let players = Arc::new(MockPlayerRepository::avec_erreur_lecture(
        DatabaseError::QueryError("Query error: connection reset by peer".to_string()),
    ));
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        Arc::new(MockNewsRepository::default()),
        players,
    )
    .await;

    // Act (route publique, sans token)
    let req = test::TestRequest::get().uri("/joueurs").to_request();
    let resp = test::call_service(&app, req).await;

    // Assert
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    let message = body["message"].as_str().unwrap();
    assert_eq!(message, "lecture des joueurs : erreur interne");
    assert!(
        !message.contains("connection reset"),
        "fuite SQLx : {message}"
    );
}

// ============================================
// TESTS de non-régression — NotFound / ValidationError inchangés
// (verts avant et après l'alignement)
// ============================================

#[actix_web::test]
async fn competition_introuvable_renvoie_toujours_404_avec_message_metier() {
    // Arrange : repository vide -> Ok(None) -> NotFound construit par le handler.
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        Arc::new(MockNewsRepository::default()),
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act
    let req = test::TestRequest::get()
        .uri(&format!("/competitions/{}", Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 404 + message métier, identiques avant/après.
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(body["message"].as_str().unwrap(), "Compétition introuvable");
}

#[actix_web::test]
async fn actualite_introuvable_renvoie_toujours_404_avec_message_metier() {
    // Arrange : repository vide -> Ok(None).
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        Arc::new(MockNewsRepository::default()),
        Arc::new(MockPlayerRepository::default()),
    )
    .await;

    // Act
    let req = test::TestRequest::get()
        .uri(&format!("/actualites/{}", Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 404 + message métier, identiques avant/après.
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(
        body["message"].as_str().unwrap(),
        "Article introuvable ou non publié"
    );
}

#[actix_web::test]
async fn validation_creation_joueur_renvoie_toujours_400_avec_message_metier() {
    // Arrange : ValidationError métier du repository (ex. email déjà utilisé).
    let players = Arc::new(MockPlayerRepository::avec_erreur_creation(
        DatabaseError::ValidationError("email déjà utilisé".to_string()),
    ));
    let app = build_app(
        Arc::new(MockCompetitionRepository::default()),
        Arc::new(MockNewsRepository::default()),
        players,
    )
    .await;

    // Act
    let req = test::TestRequest::post()
        .uri("/joueurs")
        .insert_header(admin_auth())
        .set_json(player_body(Uuid::new_v4()))
        .to_request();
    let resp = test::call_service(&app, req).await;

    // Assert : 400 + message métier, identiques avant/après.
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert_eq!(body["message"].as_str().unwrap(), "email déjà utilisé");
}
