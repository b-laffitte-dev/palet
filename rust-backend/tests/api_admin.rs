//! Tests d'intégration HTTP des endpoints /admin (RBAC super admin) —
//! skill rust-tdd. Repository `users` mocké en mémoire, pas de base réelle.

use actix_web::{http::StatusCode, test, web, App};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{Database, DatabaseError, UserRepository},
    handlers::admin_handler,
    middleware::auth::extract_access_claims,
    models::user::{NewUser, RefreshToken, UserAccount},
    services::auth_service::AuthError,
    services::auth_service::{create_token, Claims, ACCESS_TOKEN_TYPE},
    AppState,
};
use palet_shared::{
    ApiResponse, UpdateUserRoleRequest, UpdateUserStatusRequest, UserProfile, UserRole, UserStatus,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::{Arc, Mutex};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

// ============================================
// MOCK
// ============================================

struct MockUserRepository {
    users: Mutex<Vec<UserAccount>>,
    tokens: Mutex<Vec<RefreshToken>>,
}

impl MockUserRepository {
    fn new() -> Self {
        Self {
            users: Mutex::new(Vec::new()),
            tokens: Mutex::new(Vec::new()),
        }
    }

    fn push_user(&self, email: &str, role: UserRole) -> UserAccount {
        let now = OffsetDateTime::now_utc();
        let user = UserAccount {
            id: Uuid::new_v4(),
            email: email.to_string(),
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
        self.users.lock().unwrap().push(user.clone());
        user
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
    async fn create_user(&self, _new_user: NewUser) -> Result<UserAccount, DatabaseError> {
        unimplemented!()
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
        let now = OffsetDateTime::now_utc();
        let rt = RefreshToken {
            id: Uuid::new_v4(),
            user_id,
            token,
            expires_at,
            revoked_at: None,
            created_at: now,
        };
        self.tokens.lock().unwrap().push(rt.clone());
        Ok(rt)
    }
    async fn find_refresh_token(&self, _t: &str) -> Result<Option<RefreshToken>, DatabaseError> {
        unimplemented!()
    }
    async fn revoke_refresh_token(&self, _t: &str) -> Result<(), DatabaseError> {
        unimplemented!()
    }
    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        let now = OffsetDateTime::now_utc();
        for rt in self.tokens.lock().unwrap().iter_mut() {
            if rt.user_id == user_id && rt.revoked_at.is_none() {
                rt.revoked_at = Some(now);
            }
        }
        Ok(())
    }
    async fn delete_expired_tokens(&self, _now: OffsetDateTime) -> Result<u64, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// HELPERS
// ============================================

fn token_for(sub: Uuid, role: UserRole) -> String {
    let claims = Claims {
        sub: sub.to_string(),
        email: "admin@example.fr".to_string(),
        role,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + Duration::hours(1)).unix_timestamp(),
    };
    create_token(&AppConfig::default().jwt_secret, &claims).expect("token")
}

macro_rules! init_app {
    ($state:expr) => {
        test::init_service(
            App::new().app_data($state.clone()).service(
                web::scope("/admin")
                    .route("/users", web::get().to(admin_handler::list_users))
                    .route(
                        "/users/{id}/role",
                        web::patch().to(admin_handler::update_user_role),
                    )
                    .route(
                        "/users/{id}/status",
                        web::patch().to(admin_handler::update_user_status),
                    ),
            ),
        )
        .await
    };
}

/// Construit un état dont le mock est pré-rempli (super admin, fan, fédération).
/// Le 4e élément est l'id du compte fédération (pour forger un token à sub réel).
async fn seeded_state() -> (web::Data<AppState>, Uuid, Uuid, Uuid) {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://localhost:5432/palet_test")
        .expect("lazy pool");
    let mut db = Database::new(pool);
    let mock = MockUserRepository::new();
    let super_admin = mock.push_user("superadmin@example.fr", UserRole::SuperAdmin);
    let fan = mock.push_user("fan@example.fr", UserRole::Fan);
    let fed = mock.push_user("federation@example.fr", UserRole::Federation);
    db.users = Arc::new(mock);
    let state = web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    });
    (state, super_admin.id, fan.id, fed.id)
}

// ============================================
// TESTS
// ============================================

#[actix_web::test]
async fn list_users_requires_super_admin() {
    let (state, sa_id, _fan_id, fed_id) = seeded_state().await;
    let app = init_app!(state);

    // Sans token : 401
    let req = test::TestRequest::get().uri("/admin/users").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // Rôle fédération insuffisant : 403
    let req = test::TestRequest::get()
        .uri("/admin/users")
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(fed_id, UserRole::Federation)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Super admin : 200 + liste des profils
    let req = test::TestRequest::get()
        .uri("/admin/users")
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
        ))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<Vec<UserProfile>> = test::read_body_json(resp).await;
    assert_eq!(body.data.len(), 3);
}

#[actix_web::test]
async fn update_user_role_changes_role() {
    let (state, sa_id, fan_id, _fed_id) = seeded_state().await;
    let app = init_app!(state);

    let req = test::TestRequest::patch()
        .uri(&format!("/admin/users/{fan_id}/role"))
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
        ))
        .set_json(UpdateUserRoleRequest {
            role: UserRole::Club,
            club_id: None,
            license_number: None,
        })
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<UserProfile> = test::read_body_json(resp).await;
    assert_eq!(body.data.role, UserRole::Club);
    assert_eq!(body.data.id, fan_id);
}

#[actix_web::test]
async fn update_user_role_forbidden_on_self_and_federation() {
    let (state, sa_id, fan_id, fed_id) = seeded_state().await;
    let app = init_app!(state);

    // Modifier son propre rôle : 403 (anti-verrouillage)
    let req = test::TestRequest::patch()
        .uri(&format!("/admin/users/{sa_id}/role"))
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
        ))
        .set_json(UpdateUserRoleRequest {
            role: UserRole::Fan,
            club_id: None,
            license_number: None,
        })
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Un fédération ne peut pas changer de rôle : 403
    let req = test::TestRequest::patch()
        .uri(&format!("/admin/users/{fan_id}/role"))
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(fed_id, UserRole::Federation)),
        ))
        .set_json(UpdateUserRoleRequest {
            role: UserRole::SuperAdmin,
            club_id: None,
            license_number: None,
        })
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn update_user_role_unknown_user_is_404() {
    let (state, sa_id, _fan_id, _fed_id) = seeded_state().await;
    let app = init_app!(state);

    let req = test::TestRequest::patch()
        .uri(&format!("/admin/users/{}/role", Uuid::new_v4()))
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
        ))
        .set_json(UpdateUserRoleRequest {
            role: UserRole::Joueur,
            club_id: None,
            license_number: None,
        })
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn update_user_status_suspends_account() {
    let (state, sa_id, fan_id, _fed_id) = seeded_state().await;
    let app = init_app!(state);

    let req = test::TestRequest::patch()
        .uri(&format!("/admin/users/{fan_id}/status"))
        .insert_header((
            "Authorization",
            format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
        ))
        .set_json(UpdateUserStatusRequest {
            status: UserStatus::Suspended,
        })
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: ApiResponse<UserProfile> = test::read_body_json(resp).await;
    assert_eq!(body.data.status, UserStatus::Suspended);
}

// ---------------------------------------------------------------------------
// Issue #34 : un access token émis avant suspension / changement de rôle ne
// doit plus être accepté tel quel — extract_access_claims resynchronise le
// compte depuis la base à chaque requête authentifiée.
// ---------------------------------------------------------------------------

fn req_with_token(state: &web::Data<AppState>, token: &str) -> actix_web::HttpRequest {
    test::TestRequest::get()
        .app_data(state.clone())
        .insert_header(("Authorization", format!("Bearer {token}")))
        .to_http_request()
}

#[actix_web::test]
async fn extract_access_claims_rejette_un_compte_suspendu_issue34() {
    let (state, sa_id, fan_id, _fed_id) = seeded_state().await;
    let app = init_app!(state.clone());

    let fan_token = token_for(fan_id, UserRole::Fan);
    let req = req_with_token(&state, &fan_token);
    // compte actif : le token est accepté
    assert!(extract_access_claims(&req).await.is_ok());

    // le super admin suspend le compte fan
    let resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/admin/users/{fan_id}/status"))
            .insert_header((
                "Authorization",
                format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
            ))
            .set_json(palet_shared::UpdateUserStatusRequest {
                status: UserStatus::Suspended,
            })
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    // le MÊME access token (émis avant la suspension) doit maintenant être
    // refusé par l'extracteur, sur n'importe quelle route protégée
    let err = extract_access_claims(&req)
        .await
        .expect_err("token suspendu");
    assert!(
        matches!(err, AuthError::Unauthorized(_)),
        "attendu Unauthorized, reçu {err:?}"
    );
}

#[actix_web::test]
async fn extract_access_claims_resynchronise_le_role_depuis_la_base_issue34() {
    let (state, sa_id, fan_id, _fed_id) = seeded_state().await;
    let app = init_app!(state.clone());

    let fan_token = token_for(fan_id, UserRole::Fan);
    let req = req_with_token(&state, &fan_token);
    let claims = extract_access_claims(&req).await.expect("token actif");
    assert_eq!(claims.role, UserRole::Fan);

    // promotion en club via l'API admin
    let resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/admin/users/{fan_id}/role"))
            .insert_header((
                "Authorization",
                format!("Bearer {}", token_for(sa_id, UserRole::SuperAdmin)),
            ))
            .set_json(palet_shared::UpdateUserRoleRequest {
                role: UserRole::Club,
                club_id: None,
                license_number: None,
            })
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    // l'ancien token reflète immédiatement le nouveau rôle (resync depuis la base)
    let claims = extract_access_claims(&req)
        .await
        .expect("token après promotion");
    assert_eq!(claims.role, UserRole::Club);
}

#[actix_web::test]
async fn extract_access_claims_rejette_un_compte_inconnu_issue34() {
    let (state, _sa_id, _fan_id, _fed_id) = seeded_state().await;
    // sub aléatoire : aucun compte en base
    let req = req_with_token(&state, &token_for(Uuid::new_v4(), UserRole::Fan));
    let err = extract_access_claims(&req).await.expect_err("sub inconnu");
    assert!(matches!(err, AuthError::Unauthorized(_)));
}
