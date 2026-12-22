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
    db::{ClubRepository, Database, DatabaseError, UserRepository},
    handlers::club_handler,
    models::user::{RefreshToken, UserAccount},
    AppState,
};
use palet_shared::{
    ApiResponse, Club, ClubDivision, ClubStatus, CreateClubRequest, Division, PaginatedResponse,
    SocialLinks, UpdateClubRequest, UserRole, UserStatus,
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
    async fn get_clubs_by_division(&self, _d: Uuid) -> Result<Vec<Club>, DatabaseError> {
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
    async fn get_club_by_code(&self, _code: &str) -> Result<Option<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn get_club_divisions(&self, _club_id: Uuid) -> Result<Vec<Division>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn add_division_to_club(
        &self,
        _club_id: Uuid,
        _division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn remove_division_from_club(
        &self,
        _club_id: Uuid,
        _division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
    async fn get_club_division_assignments(
        &self,
        _club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError> {
        unimplemented!("hors périmètre de ces tests")
    }
}

/// Mock users : find_by_id suffit (issue #34 — les extracteurs relisent le
/// compte en base à chaque requête authentifiée).
struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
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
        _new_user: palet_backend::models::user::NewUser,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn find_by_email(&self, _email: &str) -> Result<Option<UserAccount>, DatabaseError> {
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
    async fn find_by_license(&self, _license: &str) -> Result<Option<UserAccount>, DatabaseError> {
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
        _role: &UserRole,
        _club_id: Option<Uuid>,
        _license_number: Option<String>,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn update_user_status(
        &self,
        _id: Uuid,
        _status: &UserStatus,
    ) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
    }
    async fn create_refresh_token(
        &self,
        _user_id: Uuid,
        _token: String,
        _expires_at: OffsetDateTime,
    ) -> Result<RefreshToken, DatabaseError> {
        unimplemented!()
    }
    async fn find_refresh_token(
        &self,
        _token: &str,
    ) -> Result<Option<RefreshToken>, DatabaseError> {
        unimplemented!()
    }
    async fn revoke_refresh_token(&self, _token: &str) -> Result<(), DatabaseError> {
        Ok(())
    }
    async fn revoke_all_user_tokens(&self, _user_id: Uuid) -> Result<(), DatabaseError> {
        Ok(())
    }
    async fn delete_expired_tokens(&self, _now: OffsetDateTime) -> Result<u64, DatabaseError> {
        Ok(0)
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
        divisions: Vec::new(),
        federation_id: None,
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

fn test_state(clubs: Vec<Club>, users: Vec<UserAccount>) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("création du pool lazy");
    let mut db = Database::new(pool);
    db.clubs = Arc::new(MockClubRepository {
        clubs: Mutex::new(clubs),
    });
    db.users = Arc::new(MockUserRepository {
        users: Mutex::new(users),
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

/// Compte actif en mock + son access token (sub réel) — issue #34 : les
/// extracteurs relisent le compte en base, le sub du token doit exister.
fn user_and_token(role: UserRole, club_id: Option<Uuid>) -> (UserAccount, String) {
    let now = OffsetDateTime::now_utc();
    let user = UserAccount {
        id: Uuid::new_v4(),
        email: format!("{}-{role:?}-@example.fr", Uuid::new_v4().simple()),
        username: None,
        password_hash: "hash".to_string(),
        first_name: "Test".to_string(),
        last_name: "User".to_string(),
        role,
        club_id,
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
            club_id: club_id.map(|c| c.to_string()),
            token_type: ACCESS_TOKEN_TYPE.to_string(),
            iat: now.unix_timestamp(),
            exp: (now + time::Duration::hours(1)).unix_timestamp(),
        },
    )
    .expect("token");
    (user, token)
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
        app_clubs_users!($a, $b, Vec::<UserAccount>::new())
    };
}

macro_rules! app_clubs_users {
    ($a:expr, $b:expr, $users:expr) => {
        init_app!(test_state(
            vec![
                fixture_club($a, "Club A", "CLB-A"),
                fixture_club($b, "Club B", "CLB-B"),
            ],
            $users
        ))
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
    let pairs: Vec<(UserAccount, String)> = [UserRole::Fan, UserRole::Joueur, UserRole::Club]
        .iter()
        .map(|&r| user_and_token(r, None))
        .collect();
    let users: Vec<UserAccount> = pairs.iter().map(|(u, _)| u.clone()).collect();
    let tokens: Vec<String> = pairs.iter().map(|(_, t)| t.clone()).collect();
    let app = app_clubs_users!(a, b, users);
    for (i, role) in [UserRole::Fan, UserRole::Joueur, UserRole::Club]
        .iter()
        .enumerate()
    {
        let req = test::TestRequest::get()
            .uri("/clubs")
            .insert_header(bearer(&tokens[i]))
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
    let (user, token) = user_and_token(UserRole::Joueur, None);
    let app = app_clubs_users!(a, b, vec![user]);
    for id in [a, b] {
        let req = test::TestRequest::get()
            .uri(&format!("/clubs/{id}"))
            .insert_header(bearer(&token))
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
    let pairs: Vec<(UserAccount, String)> = [UserRole::Fan, UserRole::Joueur]
        .iter()
        .map(|&r| user_and_token(r, Some(a)))
        .collect();
    let users: Vec<UserAccount> = pairs.iter().map(|(u, _)| u.clone()).collect();
    let tokens: Vec<String> = pairs.iter().map(|(_, t)| t.clone()).collect();
    let app = app_clubs_users!(a, b, users);

    for (i, role) in [UserRole::Fan, UserRole::Joueur].iter().enumerate() {
        for id in [a, b] {
            let req = test::TestRequest::get()
                .uri(&format!("/clubs/{id}"))
                .insert_header(bearer(&tokens[i]))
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
    let (user, token) = user_and_token(UserRole::Club, Some(a));
    let app = app_clubs_users!(a, b, vec![user]);

    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{a}"))
        .insert_header(bearer(&token))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{b}"))
        .insert_header(bearer(&token))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn get_club_federation_et_super_admin_voient_tous_les_clubs() {
    let (a, b) = deux_clubs();
    let pairs: Vec<(UserAccount, String)> = [UserRole::Federation, UserRole::SuperAdmin]
        .iter()
        .map(|&r| user_and_token(r, None))
        .collect();
    let users: Vec<UserAccount> = pairs.iter().map(|(u, _)| u.clone()).collect();
    let tokens: Vec<String> = pairs.iter().map(|(_, t)| t.clone()).collect();
    let app = app_clubs_users!(a, b, users);
    for (i, role) in [UserRole::Federation, UserRole::SuperAdmin]
        .iter()
        .enumerate()
    {
        for id in [a, b] {
            let req = test::TestRequest::get()
                .uri(&format!("/clubs/{id}"))
                .insert_header(bearer(&tokens[i]))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::OK, "rôle {role:?} club {id}");
        }
    }
}

#[actix_web::test]
async fn get_club_inconnu_404_pour_la_federation() {
    let (a, b) = deux_clubs();
    let (user, token) = user_and_token(UserRole::Federation, None);
    let app = app_clubs_users!(a, b, vec![user]);
    let req = test::TestRequest::get()
        .uri(&format!("/clubs/{}", Uuid::new_v4()))
        .insert_header(bearer(&token))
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
    let (user, token) = user_and_token(UserRole::Joueur, Some(a));
    let app = app_clubs_users!(a, b, vec![user]);
    let body = serde_json::json!({
        "name": "Nouveau", "code": "NEW", "city": "Niort",
        "league": "D1", "division_ids": [], "federation_id": Uuid::new_v4(),
    });

    let req = test::TestRequest::post()
        .uri("/clubs")
        .set_json(&body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let req = test::TestRequest::post()
        .uri("/clubs")
        .insert_header(bearer(&token))
        .set_json(&body)
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
