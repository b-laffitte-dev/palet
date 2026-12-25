use super::*;
use crate::models::user::{NewUser, RefreshToken, UpdateUserAccount};
use async_trait::async_trait;
use std::sync::Mutex;
use time::OffsetDateTime;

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
}

#[async_trait]
impl UserRepository for MockUserRepository {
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

    async fn delete_expired_tokens(&self, _now: OffsetDateTime) -> Result<u64, DatabaseError> {
        Ok(0)
    }
}

fn service() -> AuthService {
    AuthService::new(Arc::new(MockUserRepository::new()), &AppConfig::default())
}

fn register_request() -> RegisterRequest {
    RegisterRequest {
        email: "jean.dupont@example.fr".to_string(),
        password: "motdepasse-solide".to_string(),
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
    }
}

#[test]
fn hash_et_verify_password_round_trip() {
    let hash = hash_password("motdepasse-solide").expect("hash");
    assert_ne!(hash, "motdepasse-solide");
    assert!(verify_password("motdepasse-solide", &hash));
    assert!(!verify_password("mauvais-mot-de-passe", &hash));
    assert!(!verify_password("motdepasse-solide", "hash-invalide"));
}

#[test]
fn jwt_round_trip_et_rejets() {
    let secret = "secret-de-test-suffisamment-long-pour-hs256";
    let claims = Claims {
        sub: Uuid::new_v4().to_string(),
        email: "a@b.fr".to_string(),
        role: UserRole::Fan,
        club_id: None,
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: OffsetDateTime::now_utc().unix_timestamp(),
        exp: (OffsetDateTime::now_utc() + Duration::hours(1)).unix_timestamp(),
    };
    let token = create_token(secret, &claims).expect("token");
    let back = validate_token(secret, &token, ACCESS_TOKEN_TYPE).expect("valide");
    assert_eq!(back.sub, claims.sub);
    assert!(validate_token("autre-secret", &token, ACCESS_TOKEN_TYPE).is_err());
    assert!(validate_token(secret, &token, "refresh").is_err());

    let expired = Claims {
        exp: (OffsetDateTime::now_utc() - Duration::hours(1)).unix_timestamp(),
        ..claims.clone()
    };
    let expired_token = create_token(secret, &expired).expect("token");
    assert!(validate_token(secret, &expired_token, ACCESS_TOKEN_TYPE).is_err());
}

#[actix_web::test]
async fn register_cree_un_compte_fan_et_des_tokens() {
    let service = service();
    let response = service
        .register(register_request())
        .await
        .expect("register");
    assert_eq!(response.user.role, UserRole::Fan);
    assert_eq!(response.user.email, "jean.dupont@example.fr");
    assert!(!response.token.access_token.is_empty());
    assert!(!response.token.refresh_token.is_empty());
    assert_eq!(response.token.token_type, "Bearer");
}

#[actix_web::test]
async fn register_rejette_email_invalide_et_doublon() {
    let service = service();
    let mut bad = register_request();
    bad.email = "pas-un-email".to_string();
    assert!(matches!(
        service.register(bad).await,
        Err(AuthError::Validation(_))
    ));

    service
        .register(register_request())
        .await
        .expect("register");
    assert!(matches!(
        service.register(register_request()).await,
        Err(AuthError::Conflict(_))
    ));
}

#[actix_web::test]
async fn login_ok_mauvais_mot_de_passe_et_inconnu() {
    let service = service();
    service
        .register(register_request())
        .await
        .expect("register");

    let ok = service
        .login(LoginRequest {
            email: "JEAN.DUPONT@example.fr".to_string(),
            password: "motdepasse-solide".to_string(),
        })
        .await
        .expect("login");
    assert_eq!(ok.user.first_name, "Jean");

    let wrong = LoginRequest {
        email: "jean.dupont@example.fr".to_string(),
        password: "mauvais".to_string(),
    };
    assert!(matches!(
        service.login(wrong).await,
        Err(AuthError::Unauthorized(_))
    ));

    let unknown = LoginRequest {
        email: "inconnu@example.fr".to_string(),
        password: "motdepasse-solide".to_string(),
    };
    assert!(matches!(
        service.login(unknown).await,
        Err(AuthError::Unauthorized(_))
    ));
}

#[actix_web::test]
async fn refresh_fait_la_rotation_et_revoque_l_ancien_token() {
    let service = service();
    let registered = service
        .register(register_request())
        .await
        .expect("register");

    let refreshed = service
        .refresh(RefreshTokenRequest {
            refresh_token: registered.token.refresh_token.clone(),
        })
        .await
        .expect("refresh");
    assert_ne!(
        refreshed.token.refresh_token,
        registered.token.refresh_token
    );

    let reuse = RefreshTokenRequest {
        refresh_token: registered.token.refresh_token,
    };
    assert!(matches!(
        service.refresh(reuse).await,
        Err(AuthError::Unauthorized(_))
    ));

    let unknown = RefreshTokenRequest {
        refresh_token: "token-inexistant".to_string(),
    };
    assert!(matches!(
        service.refresh(unknown).await,
        Err(AuthError::Unauthorized(_))
    ));
}

#[actix_web::test]
async fn me_renvoie_le_profil_ou_401_si_inconnu() {
    let service = service();
    let registered = service
        .register(register_request())
        .await
        .expect("register");
    let profile = service.me(registered.user.id).await.expect("me");
    assert_eq!(profile.email, "jean.dupont@example.fr");
    assert!(matches!(
        service.me(Uuid::new_v4()).await,
        Err(AuthError::Unauthorized(_))
    ));
}

#[actix_web::test]
async fn logout_revoque_le_refresh_token() {
    let service = service();
    let registered = service
        .register(register_request())
        .await
        .expect("register");
    service
        .logout(&registered.token.refresh_token)
        .await
        .expect("logout");
    assert!(matches!(
        service
            .refresh(RefreshTokenRequest {
                refresh_token: registered.token.refresh_token,
            })
            .await,
        Err(AuthError::Unauthorized(_))
    ));
}
