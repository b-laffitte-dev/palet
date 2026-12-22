//! Tests d'intégration HTTP du flux effectif d'équipe (issue #40) :
//! POST /equipes/{id}/joueurs doit renvoyer 404 "Joueur introuvable" si le
//! player_id n'existe pas, et 409 Conflict en cas de doublon (avant :
//! upsert silencieux en 201, et 500 "Erreur interne" sur violation de FK).

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{Database, DatabaseError, TeamRepository, UserRepository},
    handlers::team_handler,
    models::user::{RefreshToken, UserAccount},
    services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE},
    AppState,
};
use palet_shared::{
    Team, TeamMember, TeamMemberRole, TeamMemberWithPlayer, TeamStats, TeamStatus, UserRole,
    UserStatus,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

// ============================================
// MOCKS
// ============================================

struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
}

fn sub_for(role: UserRole) -> Uuid {
    Uuid::from_u128(0x7ab5_0000_0000_0000_0000_0000_0000_0000 + role as u128)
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

/// Mock qui reproduit le contrat réel du repository (issue #40) :
/// joueur inconnu -> NotFound, doublon -> Conflict, sinon ajout.
struct MockTeamRepository {
    teams: Mutex<Vec<Team>>,
    members: Mutex<Vec<(Uuid, Uuid)>>, // (team_id, player_id)
    known_players: Mutex<Vec<Uuid>>,
}

fn fixture_team(id: Uuid, club_id: Uuid, name: &str) -> Team {
    let now = OffsetDateTime::now_utc();
    Team {
        id,
        name: name.to_string(),
        club_id,
        division_id: None,
        captain_id: None,
        logo: None,
        stats: TeamStats::default(),
        status: TeamStatus::Active,
        created_at: now,
        updated_at: now,
    }
}

#[async_trait]
impl TeamRepository for MockTeamRepository {
    async fn create_team(
        &self,
        _n: String,
        _c: Uuid,
        _d: Option<Uuid>,
        _cap: Option<Uuid>,
    ) -> Result<Team, DatabaseError> {
        unimplemented!()
    }
    async fn get_team(&self, id: Uuid) -> Result<Option<Team>, DatabaseError> {
        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id == id)
            .cloned())
    }
    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError> {
        Ok(self.teams.lock().unwrap().clone())
    }
    async fn update_team(
        &self,
        _id: Uuid,
        _n: Option<String>,
        _d: Option<Option<Uuid>>,
        _cap: Option<Uuid>,
        _s: Option<TeamStats>,
        _st: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn delete_team(&self, _id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_club(&self, _club_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_division(&self, _division_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_status(&self, _s: TeamStatus) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_captain(&self, _c: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn search_teams(&self, _q: String) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn add_player_to_team(
        &self,
        team_id: Uuid,
        player_id: Uuid,
        role: TeamMemberRole,
        position: Option<String>,
    ) -> Result<TeamMember, DatabaseError> {
        // contrat réel : existence du joueur d'abord, puis conflit explicite
        if !self.known_players.lock().unwrap().contains(&player_id) {
            return Err(DatabaseError::NotFound(format!(
                "Joueur introuvable : {player_id}"
            )));
        }
        let mut members = self.members.lock().unwrap();
        if members.contains(&(team_id, player_id)) {
            return Err(DatabaseError::Conflict(
                "Ce joueur fait déjà partie de l'effectif de cette équipe".to_string(),
            ));
        }
        members.push((team_id, player_id));
        Ok(TeamMember {
            team_id,
            player_id,
            role,
            position,
            joined_at: OffsetDateTime::now_utc(),
        })
    }
    async fn remove_player_from_team(&self, _t: Uuid, _p: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn get_team_members(&self, _t: Uuid) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_of_player(&self, _player_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
}

fn token_for(role: UserRole, sub: Uuid) -> String {
    let claims = Claims {
        sub: sub.to_string(),
        email: "admin@example.fr".to_string(),
        role,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + time::Duration::hours(1)).unix_timestamp(),
    };
    create_token(&AppConfig::default().jwt_secret, &claims).expect("token")
}

fn auth_header(role: UserRole) -> (actix_web::http::header::HeaderName, String) {
    (
        actix_web::http::header::AUTHORIZATION,
        format!("Bearer {}", token_for(role, sub_for(role))),
    )
}

fn test_state(teams: Arc<MockTeamRepository>) -> web::Data<AppState> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_millis(500))
        .connect_lazy("postgres://palet:palet@localhost:5432/palet")
        .expect("pool lazy");
    let mut db = Database::new(pool);
    db.teams = teams;
    db.users = Arc::new(MockUserRepository {
        users: Mutex::new(vec![fixture_user(UserRole::SuperAdmin)]),
    });
    web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    })
}

macro_rules! init_app {
    ($repo:expr) => {
        test::init_service(
            App::new().app_data(test_state($repo)).service(
                web::scope("/equipes")
                    .route(
                        "/{id}/joueurs",
                        web::post().to(team_handler::add_team_member),
                    )
                    .route(
                        "/{id}/joueurs/{player_id}",
                        web::delete().to(team_handler::remove_team_member),
                    )
                    .route("/{id}/effectif", web::get().to(team_handler::get_effectif)),
            ),
        )
        .await
    };
}

// ============================================
// TESTS — issue #40
// ============================================

fn setup() -> (Arc<MockTeamRepository>, Uuid, Uuid) {
    let club_id = Uuid::new_v4();
    let team_id = Uuid::new_v4();
    let player_id = Uuid::new_v4();
    let repo = Arc::new(MockTeamRepository {
        teams: Mutex::new(vec![fixture_team(team_id, club_id, "E2E40")]),
        members: Mutex::new(Vec::new()),
        known_players: Mutex::new(vec![player_id]),
    });
    (repo, team_id, player_id)
}

#[actix_web::test]
async fn ajout_membre_valide_renvoie_201() {
    let (repo, team_id, player_id) = setup();
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/equipes/{team_id}/joueurs"))
        .insert_header(auth_header(UserRole::SuperAdmin))
        .set_json(serde_json::json!({ "player_id": player_id }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[actix_web::test]
async fn doublon_membre_renvoie_409_pas_201() {
    let (repo, team_id, player_id) = setup();
    // le joueur est déjà membre
    repo.members.lock().unwrap().push((team_id, player_id));
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/equipes/{team_id}/joueurs"))
        .insert_header(auth_header(UserRole::SuperAdmin))
        .set_json(serde_json::json!({ "player_id": player_id }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert!(body["message"].as_str().unwrap().contains("déjà partie"));
}

#[actix_web::test]
async fn joueur_inconnu_renvoie_404_pas_500() {
    let (repo, team_id, _player_id) = setup();
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/equipes/{team_id}/joueurs"))
        .insert_header(auth_header(UserRole::SuperAdmin))
        .set_json(serde_json::json!({ "player_id": Uuid::new_v4() }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], false);
    assert!(body["message"]
        .as_str()
        .unwrap()
        .contains("Joueur introuvable"));
}

#[actix_web::test]
async fn equipe_inconnue_renvoie_404() {
    let (repo, _team_id, player_id) = setup();
    let app = init_app!(repo);

    let req = test::TestRequest::post()
        .uri(&format!("/equipes/{}/joueurs", Uuid::new_v4()))
        .insert_header(auth_header(UserRole::SuperAdmin))
        .set_json(serde_json::json!({ "player_id": player_id }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["message"]
        .as_str()
        .unwrap()
        .contains("Équipe introuvable"));
}
