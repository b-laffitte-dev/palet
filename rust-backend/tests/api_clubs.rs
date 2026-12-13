//! Tests d'intégration HTTP des endpoints /clubs (skill rust-tdd).
//!
//! Règle RBAC testée ici :
//! - `GET /clubs` : tout compte connecté voit la liste complète (401 sinon).
//! - `GET /clubs/{id}` : tout compte connecté, mais hors rôle fédération+ le
//!   détail est réservé au club du compte (`club_id` des claims) -> 403 sinon.
//! - `POST /clubs` : réservé à l'administration (fédération+).
//!
//! Le pool est "lazy" (aucune base réelle requise) : le repository `clubs`
//! est remplacé par un mock en mémoire via le champ public de `Database`.

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE};
use palet_backend::{
    config::AppConfig,
    db::{ClubRepository, Database, DatabaseError},
    handlers::club_handler,
    AppState,
};
use palet_shared::{
    ApiResponse, Club, ClubStatus, CreateClubRequest, PaginatedResponse, SocialLinks,
    UpdateClubRequest, UserRole,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

struct MockClubRepository {
    clubs: Mutex<Vec<Club>>,
}

#[async_trait]
impl ClubRepository for MockClubRepository {
    async fn create_club(&self, _r: CreateClubRequest) -> Result<Club, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_club(&self, id: Uuid) -> Result<Option<Club>, DatabaseError> {
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == id)
            .cloned())
    }
    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        Ok(self.clubs.lock().unwrap().clone())
    }
    async fn update_club(
        &self,
        _id: Uuid,
        _r: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn delete_club(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_clubs_by_league(&self, _l: String) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_clubs_by_division(&self, _d: String) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_clubs_by_status(&self, _s: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_clubs_by_federation(&self, _f: Uuid) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn search_clubs(&self, _q: String) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
}

fn fixture_club(id: Uuid, name: &str, code: &str) -> Club {
    let now = OffsetDateTime::now_utc();
    Club {
        id,
        name: name.to_string(),
        nickname: None,
        code: code.to_string(),
        logo: None,
        address: None,
        city: "La Roche-sur-Yon".to_string(),
        postal_code: Some("85000".to_string()),
        league: "Vendée".to_string(),
        division: "D1".to_string(),
        status: ClubStatus::Active,
        players_count: 3,
        teams_count: 1,
        contact_email: None,
        contact_phone: None,
        website: None,
        social: SocialLinks::default(),
        created_at: now,
        updated_at: now,
    }
}

fn test_state(clubs: Vec<Club>) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("création du pool lazy");
    let mut db = Database::new(pool);
    db.clubs = Arc::new(MockClubRepository {
        clubs: Mutex::new(clubs),
    });
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

macro_rules! init_app {
    ($state:expr) => {
        test::init_service(
            App::new().app_data($state).service(
                web::scope("/clubs")
                    .route("", web::get().to(club_handler::get_clubs))
                    .route("", web::post().to(club_handler::create_club))
                    .route("/{id}", web::get().to(club_handler::get_club)),
            ),
        )
        .await
    };
}

fn claims_for(role: UserRole, club_id: Option<Uuid>) -> Claims {
    Claims {
        sub: Uuid::new_v4().to_string(),
        email: "test@example.fr".to_string(),
        role,
        club_id: club_id.map(|c| c.to_string()),
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + time::Duration::hours(1)).unix_timestamp(),
    }
}

fn token_for(role: UserRole, club_id: Option<Uuid>) -> String {
    create_token(&AppConfig::default().jwt_secret, &claims_for(role, club_id)).expect("token")
}

fn bearer(token: &str) -> (actix_web::http::header::HeaderName, String) {
    (
        actix_web::http::header::AUTHORIZATION,
        format!("Bearer {token}"),
    )
}

fn deux_clubs() -> (Uuid, Uuid) {
    (Uuid::new_v4(), Uuid::new_v4())
}

macro_rules! app_clubs {
    ($a:expr, $b:expr) => {
        init_app!(test_state(vec![
            fixture_club($a, "Club A", "CLB-A"),
            fixture_club($b, "Club B", "CLB-B"),
        ]))
    };
}

// ---------------------------------------------------------------------------
// GET /clubs — liste complète pour tout compte connecté
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn get_clubs_sans_token_401() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    let req = test::TestRequest::get().uri("/clubs").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn get_clubs_joueur_voit_tous_les_clubs() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    for role in [UserRole::Fan, UserRole::Joueur, UserRole::Club] {
        let req = test::TestRequest::get()
            .uri("/clubs")
            .insert_header(bearer(&token_for(role, None)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK, "rôle {role:?}");
        let body: ApiResponse<PaginatedResponse<Club>> = test::read_body_json(resp).await;
        assert!(body.success);
        assert_eq!(body.data.data.len(), 2, "liste complète pour {role:?}");
    }
}

// ---------------------------------------------------------------------------
// GET /clubs/{id} — périmètre : son propre club, ou fédération+ pour tout voir
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn get_club_sans_token_401() {
    let (a, _b) = deux_clubs();
    let app = app_clubs!(a, _b);
    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{a}"))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn get_club_joueur_sans_club_403_sur_tout() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    for id in [a, b] {
        let req = test::TestRequest::get()
            .uri(&format!("/clubs/{id}"))
            .insert_header(bearer(&token_for(UserRole::Joueur, None)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }
}

#[actix_web::test]
async fn get_club_joueur_ou_fan_refuse_meme_avec_club_id_forge_issue33() {
    // Issue #33 : hors fédération+, seul un responsable de club (role Club)
    // peut lire un détail club. Un fan/joueur porteur d'un club_id forgé
    // (ex. posé à l'inscription avant le correctif) est refusé partout.
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);

    for role in [UserRole::Fan, UserRole::Joueur] {
        for id in [a, b] {
            let req = test::TestRequest::get()
                .uri(&format!("/clubs/{id}"))
                .insert_header(bearer(&token_for(role, Some(a))))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "{role:?} avec club_id {a} sur /clubs/{id}"
            );
        }
    }
}

#[actix_web::test]
async fn get_club_role_club_limite_a_son_club() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);

    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{a}"))
        .insert_header(bearer(&token_for(UserRole::Club, Some(a))))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{b}"))
        .insert_header(bearer(&token_for(UserRole::Club, Some(a))))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn get_club_federation_et_super_admin_voient_tous_les_clubs() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    for role in [UserRole::Federation, UserRole::SuperAdmin] {
        for id in [a, b] {
            let req = test::TestRequest::get()
                .uri(&format!("/clubs/{id}"))
                .insert_header(bearer(&token_for(role, None)))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::OK, "rôle {role:?} club {id}");
        }
    }
}

#[actix_web::test]
async fn get_club_inconnu_404_pour_la_federation() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{}", Uuid::new_v4()))
        .insert_header(bearer(&token_for(UserRole::Federation, None)))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// POST /clubs — administration uniquement
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn create_club_sans_token_401_joueur_403() {
    let (a, b) = deux_clubs();
    let app = app_clubs!(a, b);
    let body = serde_json::json!({
        "name": "Nouveau", "code": "NEW", "city": "Niort",
        "league": "D1", "division": "D1", "federation_id": Uuid::new_v4(),
    });

    let req = test::TestRequest::post()
        .uri("/clubs")
        .set_json(&body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = test::TestRequest::post()
        .uri("/clubs")
        .insert_header(bearer(&token_for(UserRole::Joueur, Some(a))))
        .set_json(&body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
