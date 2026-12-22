//! Mocks in-memory des repositories + harness de test pour les endpoints
//! `/admin/*` (super admin). Aucune base réelle : pool `connect_lazy` et
//! repositories remplacés dans `Database` (champs `Arc<dyn …>` publics).

use actix_http::Request;
use actix_web::dev::{Service, ServiceResponse};
use actix_web::{web, App, Scope};
use async_trait::async_trait;
use palet_backend::{
    config::AppConfig,
    db::{
        AvailabilityRepository, ChampionshipRepository, ClubRepository, CompetitionRepository,
        Database, DatabaseError, DivisionRepository, FederationRepository, MatchRepository,
        NewsRepository, NotificationRepository, PlayerRepository, TeamRepository, UserRepository,
    },
    handlers::{admin_handler, superadmin_handler},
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
// SAMPLES (constructeurs complets des objets métier)
// ============================================

pub fn sample_federation(id: Uuid, name: &str, slug: &str) -> Federation {
    Federation {
        id,
        name: name.to_string(),
        slug: slug.to_string(),
        description: None,
        created_at: OffsetDateTime::now_utc(),
    }
}

pub fn sample_club(id: Uuid) -> Club {
    let now = OffsetDateTime::now_utc();
    Club {
        id,
        name: format!("Club {id}"),
        nickname: None,
        code: format!("C{}", &id.simple().to_string()[..6]),
        logo: None,
        address: None,
        city: "Niort".to_string(),
        postal_code: Some("79000".to_string()),
        league: "Deux-Sèvres".to_string(),
        divisions: vec![],
        federation_id: None,
        status: ClubStatus::Active,
        players_count: 0,
        teams_count: 0,
        contact_email: Some("contact@club.fr".to_string()),
        contact_phone: None,
        website: None,
        social: SocialLinks::default(),
        created_at: now,
        updated_at: now,
    }
}

#[allow(dead_code)]
pub fn sample_division(id: Uuid, name: &str, league: &str, season: &str) -> Division {
    let now = OffsetDateTime::now_utc();
    Division {
        id,
        name: name.to_string(),
        league: league.to_string(),
        season: season.to_string(),
        position: 1,
        created_at: now,
        updated_at: now,
    }
}

#[allow(dead_code)]
pub fn sample_player(id: Uuid, club_id: Uuid) -> Player {
    let now = OffsetDateTime::now_utc();
    Player {
        id,
        first_name: "Jean".to_string(),
        last_name: "Martin".to_string(),
        full_name: "Jean Martin".to_string(),
        alias: None,
        email: format!("joueur-{id}@example.fr"),
        photo: None,
        status: PlayerStatus::Active,
        birth_date: now,
        age: 30,
        birth_place: None,
        nationality: "Française".to_string(),
        dominant_hand: DominantHand::Right,
        play_style: None,
        phone: None,
        address: None,
        city: None,
        postal_code: None,
        club_id,
        club_number: None,
        category: "senior".to_string(),
        license_number: "79-00001".to_string(),
        license_date: now,
        license_status: LicenseStatus::Valid,
        registration_date: now,
        created_at: now,
        updated_at: now,
    }
}

pub fn player_from_request(id: Uuid, request: &CreatePlayerRequest) -> Player {
    let now = OffsetDateTime::now_utc();
    Player {
        id,
        first_name: request.first_name.clone(),
        last_name: request.last_name.clone(),
        full_name: format!("{} {}", request.first_name, request.last_name),
        alias: None,
        email: request.email.clone(),
        photo: None,
        status: PlayerStatus::Active,
        birth_date: request.birth_date,
        age: 30,
        birth_place: None,
        nationality: request.nationality.clone(),
        dominant_hand: request.dominant_hand.clone(),
        play_style: None,
        phone: None,
        address: None,
        city: None,
        postal_code: None,
        club_id: request.club_id,
        club_number: None,
        category: request.category.clone(),
        license_number: request.license_number.clone().unwrap_or_default(),
        license_date: request.license_date.unwrap_or(now),
        license_status: LicenseStatus::Valid,
        registration_date: now,
        created_at: now,
        updated_at: now,
    }
}

pub fn sample_team(id: Uuid, name: &str, club_id: Uuid) -> Team {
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

pub fn sample_competition(id: Uuid, name: &str, organizer_id: Uuid) -> CompetitionEvent {
    let now = OffsetDateTime::now_utc();
    CompetitionEvent {
        id,
        name: name.to_string(),
        code: None,
        competition_type: CompetitionType::Tournament,
        category: CompetitionCategory::Doublette,
        material: CompetitionMaterial::Fonte,
        season: "2026-2027".to_string(),
        description: None,
        location: None,
        format: CompetitionFormat::Knockout,
        registration_start: None,
        registration_end: None,
        start_date: None,
        end_date: None,
        status: CompetitionStatus::Pending,
        max_teams: Some(8),
        registered_teams: 0,
        fee: None,
        is_public: true,
        organizer_id,
        created_at: now,
        updated_at: now,
    }
}

pub fn sample_championship(id: Uuid, name: &str, organizer_id: Uuid) -> Championship {
    let now = OffsetDateTime::now_utc();
    Championship {
        id,
        name: name.to_string(),
        code: None,
        season: "2026-2027".to_string(),
        description: None,
        league: "Deux-Sèvres".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        status: CompetitionStatus::Pending,
        current_journee: None,
        current_phase: None,
        organizer_id,
        created_at: now,
        updated_at: now,
    }
}

pub fn sample_match(id: Uuid, competition_id: Uuid, team1_id: Uuid, team2_id: Uuid) -> Match {
    let now = OffsetDateTime::now_utc();
    Match {
        id,
        competition_id,
        competition_type: CompetitionType::Tournament,
        journee: None,
        phase: None,
        round: None,
        team1_id,
        team2_id,
        team1_score: None,
        team2_score: None,
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: None,
        current_scores: None,
        status: MatchStatus::Scheduled,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: now,
        time: None,
        location: None,
        duration: None,
        created_at: now,
        updated_at: now,
        started_at: None,
        ended_at: None,
    }
}

pub fn sample_news(id: Uuid, title: &str, author_id: Uuid) -> NewsArticle {
    let now = OffsetDateTime::now_utc();
    NewsArticle {
        id,
        title: title.to_string(),
        slug: slugify(title),
        excerpt: None,
        content: "contenu".to_string(),
        image: None,
        category: "general".to_string(),
        author_id: Some(author_id),
        author_name: None,
        published: false,
        published_at: None,
        created_at: now,
        updated_at: now,
    }
}

// ============================================
// MOCK USERS
// ============================================

pub struct MockUserRepository {
    pub users: Mutex<Vec<UserAccount>>,
    pub tokens: Mutex<Vec<RefreshToken>>,
}

impl MockUserRepository {
    pub fn new() -> Self {
        Self {
            users: Mutex::new(Vec::new()),
            tokens: Mutex::new(Vec::new()),
        }
    }

    pub fn push_user(&self, email: &str, role: UserRole) -> UserAccount {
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
    async fn create_user(&self, new_user: NewUser) -> Result<UserAccount, DatabaseError> {
        let mut users = self.users.lock().unwrap();
        if users.iter().any(|u| u.email == new_user.email) {
            return Err(DatabaseError::ValidationError(format!(
                "Un compte existe déjà pour {}",
                new_user.email
            )));
        }
        let now = OffsetDateTime::now_utc();
        let user = UserAccount {
            id: Uuid::new_v4(),
            email: new_user.email,
            username: None,
            password_hash: new_user.password_hash,
            first_name: new_user.first_name,
            last_name: new_user.last_name,
            role: new_user.role,
            club_id: new_user.club_id,
            license_number: new_user.license_number,
            category: "senior".to_string(),
            status: new_user.status,
            email_verified: false,
            last_login: None,
            created_at: now,
            updated_at: now,
        };
        users.push(user.clone());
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
    async fn find_by_license(&self, license: &str) -> Result<Option<UserAccount>, DatabaseError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.license_number.as_deref() == Some(license))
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
    async fn update_user(
        &self,
        id: Uuid,
        changes: UpdateUserAccount,
    ) -> Result<UserAccount, DatabaseError> {
        let mut users = self.users.lock().unwrap();
        let user = users
            .iter_mut()
            .find(|u| u.id == id)
            .ok_or_else(|| DatabaseError::NotFound(format!("utilisateur {id} introuvable")))?;
        if let Some(e) = changes.email {
            user.email = e;
        }
        if let Some(f) = changes.first_name {
            user.first_name = f;
        }
        if let Some(l) = changes.last_name {
            user.last_name = l;
        }
        if let Some(p) = changes.password_hash {
            user.password_hash = p;
        }
        if let Some(r) = changes.role {
            user.role = r;
        }
        if let Some(c) = changes.club_id {
            user.club_id = c;
        }
        if let Some(l) = changes.license_number {
            user.license_number = l;
        }
        if let Some(s) = changes.status {
            user.status = s;
        }
        Ok(user.clone())
    }
    async fn delete_user(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut users = self.users.lock().unwrap();
        let before = users.len();
        users.retain(|u| u.id != id);
        Ok(users.len() != before)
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
        let now = OffsetDateTime::now_utc();
        for t in self.tokens.lock().unwrap().iter_mut() {
            if t.token == token && t.revoked_at.is_none() {
                t.revoked_at = Some(now);
            }
        }
        Ok(())
    }
    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        let now = OffsetDateTime::now_utc();
        for t in self.tokens.lock().unwrap().iter_mut() {
            if t.user_id == user_id && t.revoked_at.is_none() {
                t.revoked_at = Some(now);
            }
        }
        Ok(())
    }
    async fn delete_expired_tokens(&self, _now: OffsetDateTime) -> Result<u64, DatabaseError> {
        Ok(0)
    }
}

// ============================================
// MOCK FEDERATIONS
// ============================================

pub struct MockFederationRepository {
    pub items: Mutex<Vec<Federation>>,
}

impl MockFederationRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl FederationRepository for MockFederationRepository {
    async fn create_federation(
        &self,
        request: CreateFederationRequest,
    ) -> Result<Federation, DatabaseError> {
        let (name, slug) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let mut items = self.items.lock().unwrap();
        if items.iter().any(|f| f.slug == slug) {
            return Err(DatabaseError::Conflict(format!(
                "Le slug {slug} est déjà utilisé"
            )));
        }
        let f = sample_federation(Uuid::new_v4(), &name, &slug);
        items.push(f.clone());
        Ok(f)
    }
    async fn get_federation(&self, id: Uuid) -> Result<Option<Federation>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|f| f.id == id)
            .cloned())
    }
    async fn get_federation_by_slug(
        &self,
        slug: &str,
    ) -> Result<Option<Federation>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|f| f.slug == slug)
            .cloned())
    }
    async fn get_federations(&self) -> Result<Vec<Federation>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_federation(
        &self,
        id: Uuid,
        request: UpdateFederationRequest,
    ) -> Result<Option<Federation>, DatabaseError> {
        let slug = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let mut items = self.items.lock().unwrap();
        let Some(f) = items.iter_mut().find(|f| f.id == id) else {
            return Ok(None);
        };
        if let Some(n) = request.name {
            f.name = n;
        }
        if let Some(s) = slug {
            f.slug = s;
        }
        if let Some(d) = request.description {
            f.description = Some(d);
        }
        Ok(Some(f.clone()))
    }
    async fn delete_federation(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|f| f.id != id);
        Ok(items.len() != before)
    }
}

// ============================================
// MOCK CLUBS
// ============================================

pub struct MockClubRepository {
    pub items: Mutex<Vec<Club>>,
    /// Si renseignée, `delete_club` renvoie cette erreur (ex. simuler une
    /// violation de clé étrangère 23503 -> 409, issue #51).
    pub delete_error: Mutex<Option<DatabaseError>>,
}

impl MockClubRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
            delete_error: Mutex::new(None),
        }
    }
}

#[async_trait]
impl ClubRepository for MockClubRepository {
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError> {
        let mut club = sample_club(Uuid::new_v4());
        club.name = request.name;
        club.code = request.code;
        club.city = request.city;
        club.league = request.league;
        // Migration 0016 : `division: String` -> `division_ids: Vec<Uuid>`.
        // Le mock n'a pas de référentiel de divisions : on conserve les IDs
        // dans des `Division` placeholder (seul `id` est significatif).
        club.divisions = request
            .division_ids
            .iter()
            .map(|&div_id| sample_division(div_id, "Division", &club.league, "2026-2027"))
            .collect();
        club.federation_id = Some(request.federation_id);
        self.items.lock().unwrap().push(club.clone());
        Ok(club)
    }
    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .cloned())
    }
    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(c) = items.iter_mut().find(|c| c.id == club_id) else {
            return Ok(None);
        };
        if let Some(v) = request.name {
            c.name = v;
        }
        if let Some(v) = request.code {
            c.code = v;
        }
        if let Some(v) = request.city {
            c.city = v;
        }
        if let Some(v) = request.league {
            c.league = v;
        }
        if let Some(ids) = request.division_ids {
            // `Some(vec![])` = retire toutes les divisions (même sémantique
            // que le repository Postgres, migration 0016).
            c.divisions = ids
                .iter()
                .map(|&div_id| sample_division(div_id, "Division", &c.league, "2026-2027"))
                .collect();
        }
        if let Some(v) = request.federation_id {
            c.federation_id = v;
        }
        Ok(Some(c.clone()))
    }
    async fn delete_club(&self, club_id: Uuid) -> Result<bool, DatabaseError> {
        if let Some(e) = self.delete_error.lock().unwrap().take() {
            return Err(e);
        }
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|c| c.id != club_id);
        Ok(items.len() != before)
    }
    async fn get_clubs_by_league(&self, _league: String) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn get_clubs_by_division(&self, _division_id: Uuid) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn get_clubs_by_status(&self, _status: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn get_clubs_by_federation(
        &self,
        _federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn search_clubs(&self, _query: String) -> Result<Vec<Club>, DatabaseError> {
        unimplemented!()
    }
    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.code == code)
            .cloned())
    }
    // Club ↔ Division (table jonction club_divisions, migration 0016)
    async fn get_club_divisions(&self, club_id: Uuid) -> Result<Vec<Division>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .map(|c| c.divisions.clone())
            .unwrap_or_default())
    }
    async fn add_division_to_club(
        &self,
        _club_id: Uuid,
        _division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!("hors périmètre")
    }
    async fn remove_division_from_club(
        &self,
        _club_id: Uuid,
        _division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!("hors périmètre")
    }
    async fn get_club_division_assignments(
        &self,
        _club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError> {
        unimplemented!("hors périmètre")
    }
}

// ============================================
// MOCK DIVISIONS
// ============================================

pub struct MockDivisionRepository {
    pub items: Mutex<Vec<Division>>,
}

impl MockDivisionRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl DivisionRepository for MockDivisionRepository {
    async fn create_division(
        &self,
        request: CreateDivisionRequest,
    ) -> Result<Division, DatabaseError> {
        let (name, league, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let mut items = self.items.lock().unwrap();
        if items
            .iter()
            .any(|d| d.league == league && d.season == season && d.name == name)
        {
            return Err(DatabaseError::ValidationError(format!(
                "La division {name} existe déjà pour {league} (saison {season})"
            )));
        }
        let position = items
            .iter()
            .filter(|d| d.league == league && d.season == season)
            .map(|d| d.position)
            .max()
            .unwrap_or(0)
            + 1;
        let now = OffsetDateTime::now_utc();
        let d = Division {
            id: Uuid::new_v4(),
            name,
            league,
            season,
            position,
            created_at: now,
            updated_at: now,
        };
        items.push(d.clone());
        Ok(d)
    }
    async fn get_division(&self, id: Uuid) -> Result<Option<Division>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.id == id)
            .cloned())
    }
    async fn get_divisions(&self, league: Option<String>) -> Result<Vec<Division>, DatabaseError> {
        let mut items = self.items.lock().unwrap().clone();
        if let Some(l) = &league {
            items.retain(|d| &d.league == l);
        }
        Ok(items)
    }
    async fn update_division(
        &self,
        id: Uuid,
        request: UpdateDivisionRequest,
    ) -> Result<Option<Division>, DatabaseError> {
        let (name, league, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let mut items = self.items.lock().unwrap();
        let Some(d) = items.iter_mut().find(|d| d.id == id) else {
            return Ok(None);
        };
        if let Some(v) = name {
            d.name = v;
        }
        if let Some(v) = league {
            d.league = v;
        }
        if let Some(v) = season {
            d.season = v;
        }
        d.updated_at = OffsetDateTime::now_utc();
        Ok(Some(d.clone()))
    }
    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|d| d.id != id);
        Ok(items.len() != before)
    }
}

// ============================================
// MOCK PLAYERS
// ============================================

pub struct MockPlayerRepository {
    pub items: Mutex<Vec<Player>>,
}

impl MockPlayerRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl PlayerRepository for MockPlayerRepository {
    async fn create_player(&self, request: CreatePlayerRequest) -> Result<Player, DatabaseError> {
        let p = player_from_request(Uuid::new_v4(), &request);
        self.items.lock().unwrap().push(p.clone());
        Ok(p)
    }
    async fn get_player(&self, player_id: Uuid) -> Result<Option<Player>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.id == player_id)
            .cloned())
    }
    async fn get_players(&self) -> Result<Vec<Player>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_player(
        &self,
        player_id: Uuid,
        request: CreatePlayerRequest,
    ) -> Result<Option<Player>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(p) = items.iter_mut().find(|p| p.id == player_id) else {
            return Ok(None);
        };
        *p = player_from_request(p.id, &request);
        Ok(Some(p.clone()))
    }
    async fn delete_player(&self, player_id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|p| p.id != player_id);
        Ok(items.len() != before)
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
// MOCK TEAMS
// ============================================

pub struct MockTeamRepository {
    pub items: Mutex<Vec<Team>>,
}

impl MockTeamRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl TeamRepository for MockTeamRepository {
    async fn create_team(
        &self,
        name: String,
        club_id: Uuid,
        division_id: Option<Uuid>,
        captain_id: Option<Uuid>,
    ) -> Result<Team, DatabaseError> {
        let mut t = sample_team(Uuid::new_v4(), &name, club_id);
        t.division_id = division_id;
        t.captain_id = captain_id;
        self.items.lock().unwrap().push(t.clone());
        Ok(t)
    }
    async fn get_team(&self, team_id: Uuid) -> Result<Option<Team>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id == team_id)
            .cloned())
    }
    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_team(
        &self,
        team_id: Uuid,
        name: Option<String>,
        division_id: Option<Option<Uuid>>,
        captain_id: Option<Uuid>,
        _stats: Option<TeamStats>,
        status: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(t) = items.iter_mut().find(|t| t.id == team_id) else {
            return Ok(None);
        };
        if let Some(v) = name {
            t.name = v;
        }
        if let Some(d) = division_id {
            t.division_id = d;
        }
        if captain_id.is_some() {
            t.captain_id = captain_id;
        }
        if let Some(v) = status {
            t.status = v;
        }
        Ok(Some(t.clone()))
    }
    async fn delete_team(&self, team_id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|t| t.id != team_id);
        Ok(items.len() != before)
    }
    async fn get_teams_by_club(&self, _club_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_division(&self, _division_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_status(&self, _status: TeamStatus) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_by_captain(&self, _captain_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn search_teams(&self, _query: String) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
    async fn add_player_to_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
        _role: TeamMemberRole,
        _position: Option<String>,
    ) -> Result<TeamMember, DatabaseError> {
        unimplemented!()
    }
    async fn remove_player_from_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn get_team_members(
        &self,
        _team_id: Uuid,
    ) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError> {
        unimplemented!()
    }
    async fn get_teams_of_player(&self, _player_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// MOCK COMPETITIONS
// ============================================

pub struct MockCompetitionRepository {
    pub items: Mutex<Vec<CompetitionEvent>>,
}

impl MockCompetitionRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl CompetitionRepository for MockCompetitionRepository {
    async fn create_competition(
        &self,
        request: CreateCompetitionRequest,
    ) -> Result<CompetitionEvent, DatabaseError> {
        let mut c = sample_competition(Uuid::new_v4(), &request.name, request.organizer_id);
        c.competition_type = request.competition_type;
        c.category = request.category;
        c.material = request.material;
        c.season = request.season;
        c.location = request.location;
        c.format = request.format;
        c.max_teams = request.max_teams;
        c.fee = request.fee;
        c.is_public = request.is_public;
        self.items.lock().unwrap().push(c.clone());
        Ok(c)
    }
    async fn get_competition(&self, id: Uuid) -> Result<Option<CompetitionEvent>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == id)
            .cloned())
    }
    async fn get_competitions(
        &self,
        _competition_type: Option<CompetitionType>,
        _status: Option<CompetitionStatus>,
        _season: Option<String>,
    ) -> Result<Vec<CompetitionEvent>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_competition(
        &self,
        id: Uuid,
        request: UpdateCompetitionRequest,
    ) -> Result<Option<CompetitionEvent>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(c) = items.iter_mut().find(|c| c.id == id) else {
            return Ok(None);
        };
        if let Some(v) = request.name {
            c.name = v;
        }
        if let Some(v) = request.status {
            c.status = v;
        }
        if let Some(v) = request.location {
            c.location = Some(v);
        }
        Ok(Some(c.clone()))
    }
    async fn delete_competition(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|c| c.id != id);
        Ok(items.len() != before)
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

// ============================================
// MOCK CHAMPIONSHIPS
// ============================================

pub struct MockChampionshipRepository {
    pub items: Mutex<Vec<Championship>>,
}

impl MockChampionshipRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl ChampionshipRepository for MockChampionshipRepository {
    async fn create_championship(
        &self,
        request: CreateChampionshipRequest,
    ) -> Result<Championship, DatabaseError> {
        let mut c = sample_championship(Uuid::new_v4(), &request.name, request.organizer_id);
        c.season = request.season;
        c.league = request.league;
        c.divisions = request.divisions;
        c.total_journees = request.total_journees;
        c.classification_rules = request.classification_rules;
        self.items.lock().unwrap().push(c.clone());
        Ok(c)
    }
    async fn get_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Option<Championship>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == championship_id)
            .cloned())
    }
    async fn get_championships(&self) -> Result<Vec<Championship>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_championship(
        &self,
        championship_id: Uuid,
        request: UpdateChampionshipRequest,
    ) -> Result<Option<Championship>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(c) = items.iter_mut().find(|c| c.id == championship_id) else {
            return Ok(None);
        };
        if let Some(v) = request.name {
            c.name = v;
        }
        if let Some(v) = request.status {
            c.status = v;
        }
        if let Some(v) = request.league {
            c.league = v;
        }
        Ok(Some(c.clone()))
    }
    async fn delete_championship(&self, championship_id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|c| c.id != championship_id);
        Ok(items.len() != before)
    }
    async fn get_championships_by_league(
        &self,
        league: String,
    ) -> Result<Vec<Championship>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.league == league)
            .cloned()
            .collect())
    }
    async fn get_championships_by_season(
        &self,
        _season: String,
    ) -> Result<Vec<Championship>, DatabaseError> {
        unimplemented!()
    }
    async fn get_championships_by_status(
        &self,
        _status: CompetitionStatus,
    ) -> Result<Vec<Championship>, DatabaseError> {
        unimplemented!()
    }
    async fn get_championships_by_organizer(
        &self,
        _organizer_id: Uuid,
    ) -> Result<Vec<Championship>, DatabaseError> {
        unimplemented!()
    }
    async fn start_championship(&self, _id: Uuid) -> Result<Championship, DatabaseError> {
        unimplemented!()
    }
    async fn next_journee(&self, _id: Uuid) -> Result<Championship, DatabaseError> {
        unimplemented!()
    }
    async fn complete_championship(&self, _id: Uuid) -> Result<Championship, DatabaseError> {
        unimplemented!()
    }
    async fn get_championship_classification(
        &self,
        _id: Uuid,
        _division: Option<String>,
    ) -> Result<Vec<ChampionshipClassification>, DatabaseError> {
        unimplemented!()
    }
    async fn update_championship_classification(
        &self,
        _id: Uuid,
        _division: String,
        _classification: ChampionshipClassification,
    ) -> Result<ChampionshipClassification, DatabaseError> {
        unimplemented!()
    }
    async fn add_team_to_championship(
        &self,
        _id: Uuid,
        _team_id: Uuid,
        _division: String,
    ) -> Result<(), DatabaseError> {
        unimplemented!()
    }
    async fn remove_team_from_championship(
        &self,
        _id: Uuid,
        _team_id: Uuid,
    ) -> Result<(), DatabaseError> {
        unimplemented!()
    }
    async fn get_championship_teams(
        &self,
        _id: Uuid,
        _division: Option<String>,
    ) -> Result<Vec<ChampionshipTeam>, DatabaseError> {
        unimplemented!()
    }
    async fn validate_championship_registration(
        &self,
        _id: Uuid,
        _team_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// MOCK MATCHS
// ============================================

pub struct MockMatchRepository {
    pub items: Mutex<Vec<Match>>,
}

impl MockMatchRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl MatchRepository for MockMatchRepository {
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, DatabaseError> {
        let m = sample_match(
            Uuid::new_v4(),
            request.competition_id,
            request.team1_id,
            request.team2_id,
        );
        self.items.lock().unwrap().push(m.clone());
        Ok(m)
    }
    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|m| m.id == match_id)
            .cloned())
    }
    async fn get_matches(&self) -> Result<Vec<Match>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn get_matches_by_competition(
        &self,
        _competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn get_matches_by_status(
        &self,
        _status: MatchStatus,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(m) = items.iter_mut().find(|m| m.id == match_id) else {
            return Ok(None);
        };
        if let Some(v) = request.team1_score {
            m.team1_score = Some(v);
        }
        if let Some(v) = request.team2_score {
            m.team2_score = Some(v);
        }
        if let Some(v) = request.status {
            m.status = v;
        }
        if let Some(v) = request.verified {
            m.verified = v;
        }
        Ok(Some(m.clone()))
    }
    async fn delete_match(&self, match_id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|m| m.id != match_id);
        Ok(items.len() != before)
    }
    async fn start_match(&self, _id: Uuid) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn complete_match(
        &self,
        _id: Uuid,
        _winner: MatchWinner,
    ) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn add_manche(&self, _id: Uuid, _manche: MancheScore) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn update_manche(
        &self,
        _id: Uuid,
        _n: i32,
        _t1: i32,
        _t2: i32,
    ) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn verify_match(&self, _id: Uuid, _verifier_id: Uuid) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn unverify_match(&self, _id: Uuid) -> Result<Match, DatabaseError> {
        unimplemented!()
    }
    async fn get_matches_by_date_range(
        &self,
        _start: OffsetDateTime,
        _end: OffsetDateTime,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn get_matches_by_team(&self, _team_id: Uuid) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn get_matches_by_journee(
        &self,
        _journee: i32,
        _competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn get_championship_matches(
        &self,
        _championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
    async fn get_completed_matches_by_championship(
        &self,
        _championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// MOCK NEWS
// ============================================

pub struct MockNewsRepository {
    pub items: Mutex<Vec<NewsArticle>>,
}

impl MockNewsRepository {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl NewsRepository for MockNewsRepository {
    async fn create_article(
        &self,
        request: CreateNewsRequest,
        author_id: Uuid,
    ) -> Result<NewsArticle, DatabaseError> {
        let mut a = sample_news(Uuid::new_v4(), &request.title, author_id);
        a.content = request.content;
        a.published = request.published;
        if request.published {
            a.published_at = Some(OffsetDateTime::now_utc());
        }
        self.items.lock().unwrap().push(a.clone());
        Ok(a)
    }
    async fn get_article(&self, id: Uuid) -> Result<Option<NewsArticle>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.id == id)
            .cloned())
    }
    async fn get_article_by_slug(&self, slug: &str) -> Result<Option<NewsArticle>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.slug == slug)
            .cloned())
    }
    async fn get_published_articles(
        &self,
        _category: Option<String>,
        _query: Option<String>,
    ) -> Result<Vec<NewsArticle>, DatabaseError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.published)
            .cloned()
            .collect())
    }
    async fn get_all_articles(&self) -> Result<Vec<NewsArticle>, DatabaseError> {
        Ok(self.items.lock().unwrap().clone())
    }
    async fn update_article(
        &self,
        id: Uuid,
        request: UpdateNewsRequest,
    ) -> Result<Option<NewsArticle>, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let Some(a) = items.iter_mut().find(|a| a.id == id) else {
            return Ok(None);
        };
        if let Some(v) = request.title {
            a.title = v;
        }
        if let Some(v) = request.content {
            a.content = v;
        }
        if let Some(v) = request.published {
            a.published = v;
        }
        Ok(Some(a.clone()))
    }
    async fn delete_article(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut items = self.items.lock().unwrap();
        let before = items.len();
        items.retain(|a| a.id != id);
        Ok(items.len() != before)
    }
}

// ============================================
// MOCKS VIDES (availability, notifications)
// ============================================

pub struct MockAvailabilityRepository;

#[async_trait]
impl AvailabilityRepository for MockAvailabilityRepository {
    async fn upsert(
        &self,
        _match_id: Uuid,
        _player_id: Uuid,
        _status: AvailabilityStatus,
        _commentaire: Option<String>,
    ) -> Result<MatchAvailability, DatabaseError> {
        unimplemented!()
    }
    async fn get_for_match(
        &self,
        _match_id: Uuid,
    ) -> Result<Vec<MatchAvailability>, DatabaseError> {
        unimplemented!()
    }
    async fn get_for_player(
        &self,
        _player_id: Uuid,
    ) -> Result<Vec<MatchAvailability>, DatabaseError> {
        unimplemented!()
    }
}

pub struct MockNotificationRepository;

#[async_trait]
impl NotificationRepository for MockNotificationRepository {
    async fn create(
        &self,
        _user_id: Uuid,
        _kind: &str,
        _title: &str,
        _message: &str,
        _link: Option<&str>,
    ) -> Result<AppNotification, DatabaseError> {
        unimplemented!()
    }
    async fn list(
        &self,
        _user_id: Uuid,
        _unread_only: bool,
        _limit: i64,
    ) -> Result<Vec<AppNotification>, DatabaseError> {
        unimplemented!()
    }
    async fn count_unread(&self, _user_id: Uuid) -> Result<i64, DatabaseError> {
        unimplemented!()
    }
    async fn mark_read(&self, _id: Uuid, _user_id: Uuid) -> Result<bool, DatabaseError> {
        unimplemented!()
    }
    async fn mark_all_read(&self, _user_id: Uuid) -> Result<i64, DatabaseError> {
        unimplemented!()
    }
}

// ============================================
// HARNESS
// ============================================

#[allow(dead_code)] // chaque cible de test ne lit pas forcément tous les mocks
pub struct TestHarness {
    pub state: web::Data<AppState>,
    pub users: Arc<MockUserRepository>,
    pub federations: Arc<MockFederationRepository>,
    pub clubs: Arc<MockClubRepository>,
    pub divisions: Arc<MockDivisionRepository>,
    pub players: Arc<MockPlayerRepository>,
    pub teams: Arc<MockTeamRepository>,
    pub competitions: Arc<MockCompetitionRepository>,
    pub championships: Arc<MockChampionshipRepository>,
    pub matches: Arc<MockMatchRepository>,
    pub news: Arc<MockNewsRepository>,
    pub super_admin: UserAccount,
    pub fan: UserAccount,
}

/// Construit un `AppState` avec tous les repositories mockés + 2 comptes
/// (super admin et fan) pour forger des JWT de test.
pub fn harness() -> TestHarness {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://localhost:5432/palet_test")
        .expect("lazy pool");
    let mut db = Database::new(pool);

    let users = Arc::new(MockUserRepository::new());
    let super_admin = users.push_user("superadmin@example.fr", UserRole::SuperAdmin);
    let fan = users.push_user("fan@example.fr", UserRole::Fan);
    db.users = users.clone();

    let federations = Arc::new(MockFederationRepository::new());
    db.federations = federations.clone();
    let clubs = Arc::new(MockClubRepository::new());
    db.clubs = clubs.clone();
    let divisions = Arc::new(MockDivisionRepository::new());
    db.divisions = divisions.clone();
    let players = Arc::new(MockPlayerRepository::new());
    db.players = players.clone();
    let teams = Arc::new(MockTeamRepository::new());
    db.teams = teams.clone();
    let competitions = Arc::new(MockCompetitionRepository::new());
    db.competitions = competitions.clone();
    let championships = Arc::new(MockChampionshipRepository::new());
    db.championships = championships.clone();
    let matches = Arc::new(MockMatchRepository::new());
    db.matches = matches.clone();
    let news = Arc::new(MockNewsRepository::new());
    db.news = news.clone();
    db.disponibilites = Arc::new(MockAvailabilityRepository);
    db.notifications = Arc::new(MockNotificationRepository);

    let state = web::Data::new(AppState {
        db: Arc::new(db),
        config: Arc::new(AppConfig::default()),
    });

    TestHarness {
        state,
        users,
        federations,
        clubs,
        divisions,
        players,
        teams,
        competitions,
        championships,
        matches,
        news,
        super_admin,
        fan,
    }
}

/// Forge un JWT access signé avec le secret de test pour un compte donné.
pub fn token_for(user: &UserAccount) -> String {
    let config = AppConfig::default();
    let now = OffsetDateTime::now_utc();
    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        role: user.role,
        club_id: user.club_id.map(|c| c.to_string()),
        token_type: ACCESS_TOKEN_TYPE.to_string(),
        iat: now.unix_timestamp(),
        exp: (now + Duration::hours(1)).unix_timestamp(),
    };
    create_token(&config.jwt_secret, &claims).expect("token")
}

/// Scope `/admin` complet, identique à celui de `main.rs`.
pub fn admin_scope() -> Scope {
    web::scope("/admin")
        .route("/users", web::get().to(admin_handler::list_users))
        .route(
            "/users",
            web::post().to(superadmin_handler::admin_create_user),
        )
        .route(
            "/users/{id}",
            web::get().to(superadmin_handler::admin_get_user),
        )
        .route(
            "/users/{id}",
            web::put().to(superadmin_handler::admin_update_user),
        )
        .route(
            "/users/{id}",
            web::delete().to(superadmin_handler::admin_delete_user),
        )
        .route(
            "/users/{id}/role",
            web::patch().to(admin_handler::update_user_role),
        )
        .route(
            "/users/{id}/status",
            web::patch().to(admin_handler::update_user_status),
        )
        .route(
            "/clubs",
            web::get().to(superadmin_handler::admin_list_clubs),
        )
        .route(
            "/clubs",
            web::post().to(superadmin_handler::admin_create_club),
        )
        .route(
            "/clubs/{id}",
            web::get().to(superadmin_handler::admin_get_club),
        )
        .route(
            "/clubs/{id}",
            web::put().to(superadmin_handler::admin_update_club),
        )
        .route(
            "/clubs/{id}",
            web::delete().to(superadmin_handler::admin_delete_club),
        )
        .route(
            "/federations",
            web::get().to(superadmin_handler::admin_list_federations),
        )
        .route(
            "/federations",
            web::post().to(superadmin_handler::admin_create_federation),
        )
        .route(
            "/federations/{id}",
            web::get().to(superadmin_handler::admin_get_federation),
        )
        .route(
            "/federations/{id}",
            web::put().to(superadmin_handler::admin_update_federation),
        )
        .route(
            "/federations/{id}",
            web::delete().to(superadmin_handler::admin_delete_federation),
        )
        .route(
            "/divisions",
            web::get().to(superadmin_handler::admin_list_divisions),
        )
        .route(
            "/divisions",
            web::post().to(superadmin_handler::admin_create_division),
        )
        .route(
            "/divisions/{id}",
            web::get().to(superadmin_handler::admin_get_division),
        )
        .route(
            "/divisions/{id}",
            web::put().to(superadmin_handler::admin_update_division),
        )
        .route(
            "/divisions/{id}",
            web::delete().to(superadmin_handler::admin_delete_division),
        )
        .route(
            "/joueurs",
            web::get().to(superadmin_handler::admin_list_players),
        )
        .route(
            "/joueurs",
            web::post().to(superadmin_handler::admin_create_player),
        )
        .route(
            "/joueurs/{id}",
            web::get().to(superadmin_handler::admin_get_player),
        )
        .route(
            "/joueurs/{id}",
            web::put().to(superadmin_handler::admin_update_player),
        )
        .route(
            "/joueurs/{id}",
            web::delete().to(superadmin_handler::admin_delete_player),
        )
        .route(
            "/equipes",
            web::get().to(superadmin_handler::admin_list_teams),
        )
        .route(
            "/equipes",
            web::post().to(superadmin_handler::admin_create_team),
        )
        .route(
            "/equipes/{id}",
            web::get().to(superadmin_handler::admin_get_team),
        )
        .route(
            "/equipes/{id}",
            web::put().to(superadmin_handler::admin_update_team),
        )
        .route(
            "/equipes/{id}",
            web::delete().to(superadmin_handler::admin_delete_team),
        )
        .route(
            "/competitions",
            web::get().to(superadmin_handler::admin_list_competitions),
        )
        .route(
            "/competitions",
            web::post().to(superadmin_handler::admin_create_competition),
        )
        .route(
            "/competitions/{id}",
            web::get().to(superadmin_handler::admin_get_competition),
        )
        .route(
            "/competitions/{id}",
            web::put().to(superadmin_handler::admin_update_competition),
        )
        .route(
            "/competitions/{id}",
            web::delete().to(superadmin_handler::admin_delete_competition),
        )
        .route(
            "/championnats",
            web::get().to(superadmin_handler::admin_list_championships),
        )
        .route(
            "/championnats",
            web::post().to(superadmin_handler::admin_create_championship),
        )
        .route(
            "/championnats/{id}",
            web::get().to(superadmin_handler::admin_get_championship),
        )
        .route(
            "/championnats/{id}",
            web::put().to(superadmin_handler::admin_update_championship),
        )
        .route(
            "/championnats/{id}",
            web::delete().to(superadmin_handler::admin_delete_championship),
        )
        .route(
            "/matchs",
            web::get().to(superadmin_handler::admin_list_matches),
        )
        .route(
            "/matchs",
            web::post().to(superadmin_handler::admin_create_match),
        )
        .route(
            "/matchs/{id}",
            web::get().to(superadmin_handler::admin_get_match),
        )
        .route(
            "/matchs/{id}",
            web::put().to(superadmin_handler::admin_update_match),
        )
        .route(
            "/matchs/{id}",
            web::delete().to(superadmin_handler::admin_delete_match),
        )
        .route(
            "/actualites",
            web::get().to(superadmin_handler::admin_list_news),
        )
        .route(
            "/actualites",
            web::post().to(superadmin_handler::admin_create_news),
        )
        .route(
            "/actualites/{id}",
            web::get().to(superadmin_handler::admin_get_news),
        )
        .route(
            "/actualites/{id}",
            web::put().to(superadmin_handler::admin_update_news),
        )
        .route(
            "/actualites/{id}",
            web::delete().to(superadmin_handler::admin_delete_news),
        )
}

/// Monte l'app de test avec le scope `/admin` complet.
pub async fn admin_app(
    state: web::Data<AppState>,
) -> impl Service<Request, Response = ServiceResponse<actix_web::body::BoxBody>, Error = actix_web::Error>
{
    actix_web::test::init_service(App::new().app_data(state).service(admin_scope())).await
}
