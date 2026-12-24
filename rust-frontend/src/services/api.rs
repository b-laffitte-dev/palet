//! API service for Palet Vendéen Frontend
//!
//! Thin HTTP client over the Actix backend (`rust-backend`). Every public
//! method maps to an existing route, wrapped in `ApiResponse<T>`.
//!
//! Base URL resolution:
//! - `dx serve` dev server (port 8081): the API is not proxied, so we call
//!   `http://localhost:3000` directly (the backend allows any origin).
//! - production (nginx): `/api/` is proxied to the backend, so a relative
//!   `/api` base URL is used.
//!
//! `with_base_url` still allows overriding this explicitly.

use palet_shared::{
    ApiResponse, AppNotification, AuthResponse, AuthToken, AvailabilitySummary, Championship,
    ChampionshipClassification, Club, ClubStats, CompetitionEvent, CompetitionStats,
    CreateDivisionRequest, Division, LoginRequest, Match, MatchAvailability, MatchSheet,
    NewsArticle, PaginatedResponse, Player, PlayerStats, RefreshTokenRequest, RegisterRequest,
    Registration, SearchResults, SetAvailabilityRequest, Team, TeamMemberWithPlayer, UnreadCount,
    UpsertMatchSheetRequest, UserProfile,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Issue #38 : message d'erreur présenté à l'utilisateur. Sur une réponse
/// d'erreur de l'API, on extrait le `message` métier de l'`ApiResponse` ;
/// jamais l'URL interne ni le JSON brut (fallback générique sinon).
fn api_error_message(status: u16, body: &str) -> String {
    #[derive(serde::Deserialize)]
    struct ErrorBody {
        message: Option<String>,
        success: Option<bool>,
    }
    if let Ok(parsed) = serde_json::from_str::<ErrorBody>(body) {
        if parsed.success == Some(false) {
            if let Some(m) = parsed.message.filter(|m| !m.is_empty()) {
                return m;
            }
        }
    }
    format!("Erreur inattendue (HTTP {status})")
}

/// API Service for making HTTP requests to the backend
#[derive(Clone)]
pub struct ApiService {
    base_url: String,
}

impl Default for ApiService {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiService {
    /// Create a new API service with automatic base URL detection
    pub fn new() -> Self {
        Self {
            base_url: Self::detect_base_url(),
        }
    }

    /// Create a new API service with custom base URL
    pub fn with_base_url(base_url: String) -> Self {
        Self { base_url }
    }

    /// Dev server (`dx serve`, port 8081) has no reverse proxy: hit the
    /// backend directly. Everywhere else nginx proxies `/api/`.
    fn detect_base_url() -> String {
        if let Some(window) = web_sys::window() {
            if let Ok(port) = window.location().port() {
                if port == "8081" {
                    return "http://localhost:3000".to_string();
                }
            }
        }
        "/api".to_string()
    }

    /// Perform a GET request and deserialize the JSON body
    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.request_json("GET", path, None::<&serde_json::Value>)
            .await
    }

    /// Perform a POST request with a JSON body and deserialize the JSON response
    async fn post_json<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, String> {
        self.request_json("POST", path, Some(body)).await
    }

    /// Perform a PUT request with a JSON body and deserialize the JSON response
    async fn put_json<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, String> {
        self.request_json("PUT", path, Some(body)).await
    }

    /// Perform a DELETE request and deserialize the JSON response
    async fn delete_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.request_json("DELETE", path, None::<&serde_json::Value>)
            .await
    }

    /// Shared HTTP helper: fetch `path` with `method` (and optional JSON body),
    /// then deserialize the JSON body. Error responses include the body text.
    async fn request_json<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> Result<T, String> {
        self.request_json_inner(method, path, body, true).await
    }

    /// POST without a body.
    async fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        self.request_json("POST", path, None::<&serde_json::Value>)
            .await
    }

    /// Inner HTTP helper (loop, not recursion): on a 401, tries one silent
    /// token refresh (`POST /auth/refresh` with the stored refresh token),
    /// persists the new session, then replays the original request exactly once.
    async fn request_json_inner<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: Option<&impl Serialize>,
        allow_refresh_retry: bool,
    ) -> Result<T, String> {
        let mut allow_refresh = allow_refresh_retry;
        loop {
            let url = format!("{}{}", self.base_url, path);
            let window = web_sys::window().ok_or_else(|| "no window available".to_string())?;

            let init = web_sys::RequestInit::new();
            init.set_method(method);
            let headers = web_sys::Headers::new().map_err(|e| format!("headers: {e:?}"))?;
            if let Some(token) = stored_access_token() {
                headers
                    .set("Authorization", &format!("Bearer {token}"))
                    .map_err(|e| format!("authorization header: {e:?}"))?;
            }
            if let Some(body) = body {
                let json = serde_json::to_string(body)
                    .map_err(|e| format!("encoding body for {url} failed: {e}"))?;
                init.set_body(&JsValue::from_str(&json));
                headers
                    .set("Content-Type", "application/json")
                    .map_err(|e| format!("content-type header: {e:?}"))?;
            }
            init.set_headers(headers.as_ref());

            let response_value = JsFuture::from(window.fetch_with_str_and_init(&url, &init))
                .await
                .map_err(|e| format!("request to {url} failed: {e:?}"))?;
            let response: web_sys::Response = response_value
                .dyn_into()
                .map_err(|_| format!("response of {url} is not a fetch Response"))?;

            let text_value = JsFuture::from(response.text().map_err(|e| format!("{e:?}"))?)
                .await
                .map_err(|e| format!("reading body of {url} failed: {e:?}"))?;
            let response_body = text_value
                .as_string()
                .ok_or_else(|| format!("body of {url} is not a string"))?;

            // 401 -> refresh silencieux (une seule fois) puis on rejoue la requête
            if response.status() == 401 && allow_refresh && path != "/auth/refresh" {
                allow_refresh = false;
                if let Some(refresh_token) = stored_refresh_token() {
                    let refresh_req = RefreshTokenRequest { refresh_token };
                    let refreshed: Result<AuthResponse, String> = Box::pin(
                        self.request_json_inner("POST", "/auth/refresh", Some(&refresh_req), false),
                    )
                    .await;
                    if let Ok(session) = refreshed {
                        save_session(&session.token, &session.user);
                        // rejoue la requête originale avec le nouveau token
                        continue;
                    }
                    // refresh invalide/expiré : on déconnecte proprement
                    clear_session();
                }
            }

            if !response.ok() {
                // Issue #38 : message métier propre, sans URL ni JSON brut.
                return Err(api_error_message(response.status(), &response_body));
            }
            return serde_json::from_str(&response_body)
                .map_err(|e| format!("decoding {url} failed: {e}"));
        }
    }

    /// Get all clubs — GET /clubs
    pub async fn get_clubs(&self) -> Result<Vec<Club>, String> {
        // Issue #42 : la liste est paginée côté API (défaut 20) — on demande
        // explicitement le max (100) car les pages résolvent les noms de clubs.
        let response: ApiResponse<PaginatedResponse<Club>> =
            self.get_json("/clubs?limit=100").await?;
        Ok(response.data.data)
    }

    /// Get a specific club by ID — GET /clubs/{id}
    pub async fn get_club(&self, id: String) -> Result<Club, String> {
        let response: ApiResponse<Club> = self.get_json(&format!("/clubs/{id}")).await?;
        Ok(response.data)
    }

    /// Get divisions assigned to a club — GET /clubs/{id}/divisions
    pub async fn get_club_divisions(&self, id: uuid::Uuid) -> Result<Vec<Division>, String> {
        let response: ApiResponse<Vec<Division>> =
            self.get_json(&format!("/clubs/{id}/divisions")).await?;
        Ok(response.data)
    }

    /// Assign a division to a club — POST /clubs/{id}/divisions (fédération+)
    pub async fn assign_division_to_club(
        &self,
        club_id: uuid::Uuid,
        division_id: uuid::Uuid,
    ) -> Result<bool, String> {
        let body = palet_shared::AssignDivisionToClubRequest { division_id };
        let response: ApiResponse<bool> = self
            .post_json(&format!("/clubs/{club_id}/divisions"), &body)
            .await?;
        Ok(response.data)
    }

    /// Remove a division from a club — DELETE /clubs/{id}/divisions/{division_id} (fédération+)
    pub async fn remove_division_from_club(
        &self,
        club_id: uuid::Uuid,
        division_id: uuid::Uuid,
    ) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .delete_json(&format!("/clubs/{club_id}/divisions/{division_id}"))
            .await?;
        Ok(response.data)
    }

    /// Get all matches — GET /matchs
    pub async fn get_matches(&self) -> Result<Vec<Match>, String> {
        let response: ApiResponse<PaginatedResponse<Match>> = self.get_json("/matchs").await?;
        Ok(response.data.data)
    }

    /// Get matches filtered by status — GET /matchs/status/{status}
    ///
    /// `status` is one of: scheduled, in_progress, completed, postponed,
    /// cancelled, disputed.
    pub async fn get_matches_by_status(&self, status: &str) -> Result<Vec<Match>, String> {
        let response: ApiResponse<Vec<Match>> =
            self.get_json(&format!("/matchs/status/{status}")).await?;
        Ok(response.data)
    }

    /// Get all championships — GET /championnats
    pub async fn get_championships(&self) -> Result<Vec<Championship>, String> {
        let response: ApiResponse<PaginatedResponse<Championship>> =
            self.get_json("/championnats").await?;
        Ok(response.data.data)
    }

    /// Get the classification of a championship — GET /championnats/{id}/classification
    ///
    /// Returns one `ChampionshipClassification` per division.
    pub async fn get_championship_classification(
        &self,
        championship_id: uuid::Uuid,
    ) -> Result<Vec<ChampionshipClassification>, String> {
        let response: ApiResponse<Vec<ChampionshipClassification>> = self
            .get_json(&format!("/championnats/{championship_id}/classification"))
            .await?;
        Ok(response.data)
    }

    /// Get championships of a league (département) — GET /championnats/league/{league}
    pub async fn get_championships_by_league(
        &self,
        league: &str,
    ) -> Result<Vec<Championship>, String> {
        let response: ApiResponse<Vec<Championship>> = self
            .get_json(&format!("/championnats/league/{}", url_encode(league)))
            .await?;
        Ok(response.data)
    }

    /// Get divisions, optionally filtered by league — GET /divisions?league={league}
    ///
    /// Divisions are dynamic: they are created/deleted from the federal
    /// space and listed here ordered by position (tab order on the home page).
    pub async fn get_divisions(&self, league: Option<&str>) -> Result<Vec<Division>, String> {
        let path = match league {
            Some(league) => format!("/divisions?league={}", url_encode(league)),
            None => "/divisions".to_string(),
        };
        let response: ApiResponse<Vec<Division>> = self.get_json(&path).await?;
        Ok(response.data)
    }

    /// Create a division — POST /divisions (espace fédéral)
    pub async fn create_division(
        &self,
        request: &CreateDivisionRequest,
    ) -> Result<Division, String> {
        let response: ApiResponse<Division> = self.post_json("/divisions", request).await?;
        Ok(response.data)
    }

    /// Delete a division — DELETE /divisions/{id} (espace fédéral)
    pub async fn delete_division(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/divisions/{id}")).await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Auth
    // --------------------------------------------

    /// POST /auth/register — renvoie la session (auto-login)
    pub async fn register(&self, request: &RegisterRequest) -> Result<AuthResponse, String> {
        let response: ApiResponse<AuthResponse> = self.post_json("/auth/register", request).await?;
        Ok(response.data)
    }

    /// POST /auth/login
    pub async fn login(&self, request: &LoginRequest) -> Result<AuthResponse, String> {
        let response: ApiResponse<AuthResponse> = self.post_json("/auth/login", request).await?;
        Ok(response.data)
    }

    /// GET /auth/me (token requis)
    pub async fn me(&self) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> = self.get_json("/auth/me").await?;
        Ok(response.data)
    }

    /// POST /auth/refresh — rotation du refresh token
    pub async fn refresh(&self, refresh_token: &str) -> Result<AuthResponse, String> {
        let response: ApiResponse<AuthResponse> = self
            .post_json(
                "/auth/refresh",
                &RefreshTokenRequest {
                    refresh_token: refresh_token.to_string(),
                },
            )
            .await?;
        Ok(response.data)
    }

    /// POST /auth/logout — révoque le refresh token
    pub async fn logout(&self, refresh_token: &str) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .post_json(
                "/auth/logout",
                &RefreshTokenRequest {
                    refresh_token: refresh_token.to_string(),
                },
            )
            .await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Championnats & matchs
    // --------------------------------------------

    /// Get a championship by ID — GET /championnats/{id}
    pub async fn get_championship(&self, id: uuid::Uuid) -> Result<Championship, String> {
        let response: ApiResponse<Championship> =
            self.get_json(&format!("/championnats/{id}")).await?;
        Ok(response.data)
    }

    /// Get matches of a competition — GET /matchs/competition/{id}
    pub async fn get_matches_by_competition(
        &self,
        competition_id: uuid::Uuid,
    ) -> Result<Vec<Match>, String> {
        let response: ApiResponse<Vec<Match>> = self
            .get_json(&format!("/matchs/competition/{competition_id}"))
            .await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Joueurs & équipes
    // --------------------------------------------

    /// Get players, optional filters — GET /joueurs?q=&club_id=&category=
    pub async fn get_joueurs(
        &self,
        q: Option<&str>,
        club_id: Option<uuid::Uuid>,
        category: Option<&str>,
    ) -> Result<Vec<Player>, String> {
        let mut path = "/joueurs?".to_string();
        let mut sep = "";
        if let Some(q) = q {
            path.push_str(&format!("{sep}q={}", url_encode(q)));
            sep = "&";
        }
        if let Some(id) = club_id {
            path.push_str(&format!("{sep}club_id={id}"));
            sep = "&";
        }
        if let Some(c) = category {
            path.push_str(&format!("{sep}category={}", url_encode(c)));
        }
        let response: ApiResponse<Vec<Player>> = self.get_json(&path).await?;
        Ok(response.data)
    }

    /// Get a player — GET /joueurs/{id}
    pub async fn get_joueur(&self, id: uuid::Uuid) -> Result<Player, String> {
        let response: ApiResponse<Player> = self.get_json(&format!("/joueurs/{id}")).await?;
        Ok(response.data)
    }

    /// Get teams, optional filters — GET /equipes?club_id=&q=
    pub async fn get_equipes(
        &self,
        club_id: Option<uuid::Uuid>,
        q: Option<&str>,
    ) -> Result<Vec<Team>, String> {
        let mut path = "/equipes?limit=100".to_string();
        if let Some(id) = club_id {
            path.push_str(&format!("&club_id={id}"));
        }
        if let Some(q) = q {
            path.push_str(&format!("&q={}", url_encode(q)));
        }
        let response: ApiResponse<Vec<Team>> = self.get_json(&path).await?;
        Ok(response.data)
    }

    /// Get a team — GET /equipes/{id}
    pub async fn get_equipe(&self, id: uuid::Uuid) -> Result<Team, String> {
        let response: ApiResponse<Team> = self.get_json(&format!("/equipes/{id}")).await?;
        Ok(response.data)
    }

    /// Get team effectif — GET /equipes/{id}/effectif
    pub async fn get_effectif(&self, id: uuid::Uuid) -> Result<Vec<TeamMemberWithPlayer>, String> {
        let response: ApiResponse<Vec<TeamMemberWithPlayer>> =
            self.get_json(&format!("/equipes/{id}/effectif")).await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Compétitions (tournois/coupe) & inscriptions
    // --------------------------------------------

    /// Get competitions — GET /competitions?type=&status=&season=
    pub async fn get_competitions(
        &self,
        competition_type: Option<&str>,
        status: Option<&str>,
    ) -> Result<Vec<CompetitionEvent>, String> {
        let mut path = "/competitions?limit=100".to_string();
        let mut sep = "&";
        if let Some(t) = competition_type {
            path.push_str(&format!("{sep}type={t}"));
            sep = "&";
        }
        if let Some(s) = status {
            path.push_str(&format!("{sep}status={s}"));
        }
        let response: ApiResponse<Vec<CompetitionEvent>> = self.get_json(&path).await?;
        Ok(response.data)
    }

    /// Get a competition — GET /competitions/{id}
    pub async fn get_competition(&self, id: uuid::Uuid) -> Result<CompetitionEvent, String> {
        let response: ApiResponse<CompetitionEvent> =
            self.get_json(&format!("/competitions/{id}")).await?;
        Ok(response.data)
    }

    /// Get registrations — GET /competitions/{id}/inscriptions
    pub async fn get_inscriptions(&self, id: uuid::Uuid) -> Result<Vec<Registration>, String> {
        let response: ApiResponse<Vec<Registration>> = self
            .get_json(&format!("/competitions/{id}/inscriptions"))
            .await?;
        Ok(response.data)
    }

    /// Register a team — POST /competitions/{id}/inscrire (token requis)
    pub async fn inscrire(
        &self,
        id: uuid::Uuid,
        team_id: uuid::Uuid,
    ) -> Result<Registration, String> {
        let response: ApiResponse<Registration> = self
            .post_json(
                &format!("/competitions/{id}/inscrire"),
                &serde_json::json!({ "team_id": team_id }),
            )
            .await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Matchs — espace arbitre
    // --------------------------------------------

    /// Get a match — GET /matchs/{id}
    pub async fn get_match(&self, id: uuid::Uuid) -> Result<Match, String> {
        let response: ApiResponse<Match> = self.get_json(&format!("/matchs/{id}")).await?;
        Ok(response.data)
    }

    /// Start a match — POST /matchs/{id}/start (arbitre)
    pub async fn start_match(&self, id: uuid::Uuid) -> Result<Match, String> {
        let response: ApiResponse<Match> = self.post_empty(&format!("/matchs/{id}/start")).await?;
        Ok(response.data)
    }

    /// Add (or replace) a manche — POST /matchs/{id}/manche (arbitre)
    pub async fn add_manche(
        &self,
        id: uuid::Uuid,
        team1_score: i32,
        team2_score: i32,
        current_manche: i32,
    ) -> Result<Match, String> {
        let response: ApiResponse<Match> = self
            .post_json(
                &format!("/matchs/{id}/manche"),
                &serde_json::json!({
                    "team1_score": team1_score,
                    "team2_score": team2_score,
                    "current_manche": current_manche,
                }),
            )
            .await?;
        Ok(response.data)
    }

    /// Complete a match — POST /matchs/{id}/complete?winner=team1|team2|draw (arbitre)
    pub async fn complete_match(&self, id: uuid::Uuid, winner: &str) -> Result<Match, String> {
        let response: ApiResponse<Match> = self
            .post_empty(&format!("/matchs/{id}/complete?winner={winner}"))
            .await?;
        Ok(response.data)
    }

    /// Verify a completed match — POST /matchs/{id}/verify (arbitre)
    pub async fn verify_match(&self, id: uuid::Uuid) -> Result<Match, String> {
        let response: ApiResponse<Match> = self.post_empty(&format!("/matchs/{id}/verify")).await?;
        Ok(response.data)
    }

    /// Cancel the verification — POST /matchs/{id}/unverify (arbitre)
    pub async fn unverify_match(&self, id: uuid::Uuid) -> Result<Match, String> {
        let response: ApiResponse<Match> =
            self.post_empty(&format!("/matchs/{id}/unverify")).await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Feuille de match (CDSMR 79)
    // --------------------------------------------

    /// Get the match sheet — GET /matchs/{id}/feuille (public)
    pub async fn get_match_sheet(&self, id: uuid::Uuid) -> Result<MatchSheet, String> {
        let response: ApiResponse<MatchSheet> =
            self.get_json(&format!("/matchs/{id}/feuille")).await?;
        Ok(response.data)
    }

    /// Create or update the match sheet — PUT /matchs/{id}/feuille (official+)
    pub async fn upsert_match_sheet(
        &self,
        id: uuid::Uuid,
        request: &UpsertMatchSheetRequest,
    ) -> Result<MatchSheet, String> {
        let response: ApiResponse<MatchSheet> = self
            .put_json(&format!("/matchs/{id}/feuille"), request)
            .await?;
        Ok(response.data)
    }

    /// Delete the match sheet — DELETE /matchs/{id}/feuille (official+)
    pub async fn delete_match_sheet(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<()> = self.delete_json(&format!("/matchs/{id}/feuille")).await?;
        Ok(response.success)
    }

    // --------------------------------------------
    // Effectifs — espace club
    // --------------------------------------------

    /// Add a player to a team — POST /equipes/{id}/joueurs (responsable du club)
    pub async fn add_team_member(
        &self,
        team_id: uuid::Uuid,
        player_id: uuid::Uuid,
        role: Option<&str>,
    ) -> Result<TeamMemberWithPlayer, String> {
        let response: ApiResponse<TeamMemberWithPlayer> = self
            .post_json(
                &format!("/equipes/{team_id}/joueurs"),
                &serde_json::json!({
                    "player_id": player_id,
                    "role": role,
                }),
            )
            .await?;
        Ok(response.data)
    }

    /// Remove a player from a team — DELETE /equipes/{id}/joueurs/{player_id}
    pub async fn remove_team_member(
        &self,
        team_id: uuid::Uuid,
        player_id: uuid::Uuid,
    ) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .delete_json(&format!("/equipes/{team_id}/joueurs/{player_id}"))
            .await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Actualités
    // --------------------------------------------

    /// Get published news — GET /actualites?category=&q=
    pub async fn get_actualites(
        &self,
        category: Option<&str>,
        q: Option<&str>,
    ) -> Result<Vec<NewsArticle>, String> {
        let mut path = "/actualites?limit=100".to_string();
        let mut sep = "&";
        if let Some(c) = category {
            path.push_str(&format!("{sep}category={}", url_encode(c)));
            sep = "&";
        }
        if let Some(q) = q {
            path.push_str(&format!("{sep}q={}", url_encode(q)));
        }
        let response: ApiResponse<Vec<NewsArticle>> = self.get_json(&path).await?;
        Ok(response.data)
    }

    /// Get a published article — GET /actualites/{id}
    pub async fn get_actualite(&self, id: uuid::Uuid) -> Result<NewsArticle, String> {
        let response: ApiResponse<NewsArticle> =
            self.get_json(&format!("/actualites/{id}")).await?;
        Ok(response.data)
    }

    // --------------------------------------------
    // Vague 3 : recherche, dispo, notifications, stats
    // --------------------------------------------

    /// Recherche globale — GET /recherche?q=
    pub async fn search(&self, q: &str) -> Result<SearchResults, String> {
        let response: ApiResponse<SearchResults> = self
            .get_json(&format!("/recherche?q={}", url_encode(q)))
            .await?;
        Ok(response.data)
    }

    /// Dispo d'un match — GET /matchs/{id}/dispos
    pub async fn get_dispos(&self, id: uuid::Uuid) -> Result<AvailabilitySummary, String> {
        let response: ApiResponse<AvailabilitySummary> =
            self.get_json(&format!("/matchs/{id}/dispos")).await?;
        Ok(response.data)
    }

    /// Déclare une dispo — POST /matchs/{id}/dispo (connecté)
    pub async fn set_dispo(
        &self,
        id: uuid::Uuid,
        player_id: uuid::Uuid,
        status: &str,
        commentaire: Option<String>,
    ) -> Result<MatchAvailability, String> {
        let response: ApiResponse<MatchAvailability> = self
            .post_json(
                &format!("/matchs/{id}/dispo"),
                &SetAvailabilityRequest {
                    player_id,
                    status: serde_json::from_str(&format!("\"{status}\""))
                        .map_err(|e| format!("statut invalide: {e}"))?,
                    commentaire,
                },
            )
            .await?;
        Ok(response.data)
    }

    /// Notifications du compte — GET /notifications?unread=
    pub async fn get_notifications(
        &self,
        unread_only: bool,
    ) -> Result<Vec<AppNotification>, String> {
        let response: ApiResponse<Vec<AppNotification>> = self
            .get_json(&format!("/notifications?unread={unread_only}"))
            .await?;
        Ok(response.data)
    }

    /// Compteur de non lues — GET /notifications/count
    pub async fn get_unread_count(&self) -> Result<UnreadCount, String> {
        let response: ApiResponse<UnreadCount> = self.get_json("/notifications/count").await?;
        Ok(response.data)
    }

    /// Marque une notification lue — POST /notifications/{id}/lu
    pub async fn mark_notification_read(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> =
            self.post_empty(&format!("/notifications/{id}/lu")).await?;
        Ok(response.data)
    }

    /// Tout marquer comme lu — POST /notifications/tout-lu
    pub async fn mark_all_notifications_read(&self) -> Result<i64, String> {
        let response: ApiResponse<i64> = self.post_empty("/notifications/tout-lu").await?;
        Ok(response.data)
    }

    /// Stats joueur — GET /stats/joueur/{id}
    pub async fn get_player_stats(&self, id: uuid::Uuid) -> Result<PlayerStats, String> {
        let response: ApiResponse<PlayerStats> =
            self.get_json(&format!("/stats/joueur/{id}")).await?;
        Ok(response.data)
    }

    /// Stats club — GET /stats/club/{id}
    pub async fn get_club_stats(&self, id: uuid::Uuid) -> Result<ClubStats, String> {
        let response: ApiResponse<ClubStats> = self.get_json(&format!("/stats/club/{id}")).await?;
        Ok(response.data)
    }

    /// Stats compétition — GET /stats/competition/{id}
    pub async fn get_competition_stats(&self, id: uuid::Uuid) -> Result<CompetitionStats, String> {
        let response: ApiResponse<CompetitionStats> =
            self.get_json(&format!("/stats/competition/{id}")).await?;
        Ok(response.data)
    }

    /// Liste tous les utilisateurs — GET /admin/users (super admin uniquement)
    pub async fn get_admin_users(&self) -> Result<Vec<UserProfile>, String> {
        let response: ApiResponse<Vec<UserProfile>> = self.get_json("/admin/users").await?;
        Ok(response.data)
    }

    /// Change le rôle d'un utilisateur — PATCH /admin/users/{id}/role (super admin)
    pub async fn set_user_role(
        &self,
        id: uuid::Uuid,
        role: palet_shared::UserRole,
    ) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> = self
            .request_json(
                "PATCH",
                &format!("/admin/users/{id}/role"),
                Some(&palet_shared::UpdateUserRoleRequest {
                    role,
                    club_id: None,
                    license_number: None,
                }),
            )
            .await?;
        Ok(response.data)
    }

    /// Change le statut d'un compte — PATCH /admin/users/{id}/status (super admin)
    pub async fn set_user_status(
        &self,
        id: uuid::Uuid,
        status: palet_shared::UserStatus,
    ) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> = self
            .request_json(
                "PATCH",
                &format!("/admin/users/{id}/status"),
                Some(&palet_shared::UpdateUserStatusRequest { status }),
            )
            .await?;
        Ok(response.data)
    }

    // ============================================
    // Espace super admin — CRUD de tous les objets métier (/admin/*)
    // ============================================

    /// Crée un compte avec le rôle choisi — POST /admin/users
    pub async fn admin_create_user(
        &self,
        request: &palet_shared::AdminCreateUserRequest,
    ) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> = self.post_json("/admin/users", request).await?;
        Ok(response.data)
    }

    /// Détail d'un compte — GET /admin/users/{id}
    pub async fn admin_get_user(&self, id: uuid::Uuid) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> =
            self.get_json(&format!("/admin/users/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour partielle d'un compte — PUT /admin/users/{id}
    pub async fn admin_update_user(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::AdminUpdateUserRequest,
    ) -> Result<UserProfile, String> {
        let response: ApiResponse<UserProfile> = self
            .put_json(&format!("/admin/users/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un compte — DELETE /admin/users/{id}
    pub async fn admin_delete_user(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/admin/users/{id}")).await?;
        Ok(response.data)
    }

    /// Liste tous les clubs — GET /admin/clubs
    pub async fn admin_list_clubs(&self) -> Result<Vec<Club>, String> {
        let response: ApiResponse<Vec<Club>> = self.get_json("/admin/clubs").await?;
        Ok(response.data)
    }

    /// Crée un club — POST /admin/clubs
    pub async fn admin_create_club(
        &self,
        request: &palet_shared::CreateClubRequest,
    ) -> Result<Club, String> {
        let response: ApiResponse<Club> = self.post_json("/admin/clubs", request).await?;
        Ok(response.data)
    }

    /// Détail d'un club — GET /admin/clubs/{id}
    pub async fn admin_get_club(&self, id: uuid::Uuid) -> Result<Club, String> {
        let response: ApiResponse<Club> = self.get_json(&format!("/admin/clubs/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'un club — PUT /admin/clubs/{id}
    pub async fn admin_update_club(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateClubRequest,
    ) -> Result<Club, String> {
        let response: ApiResponse<Club> = self
            .put_json(&format!("/admin/clubs/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un club — DELETE /admin/clubs/{id}
    pub async fn admin_delete_club(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/admin/clubs/{id}")).await?;
        Ok(response.data)
    }

    /// Liste toutes les fédérations — GET /admin/federations
    pub async fn admin_list_federations(&self) -> Result<Vec<palet_shared::Federation>, String> {
        let response: ApiResponse<Vec<palet_shared::Federation>> =
            self.get_json("/admin/federations").await?;
        Ok(response.data)
    }

    /// Crée une fédération — POST /admin/federations
    pub async fn admin_create_federation(
        &self,
        request: &palet_shared::CreateFederationRequest,
    ) -> Result<palet_shared::Federation, String> {
        let response: ApiResponse<palet_shared::Federation> =
            self.post_json("/admin/federations", request).await?;
        Ok(response.data)
    }

    /// Détail d'une fédération — GET /admin/federations/{id}
    pub async fn admin_get_federation(
        &self,
        id: uuid::Uuid,
    ) -> Result<palet_shared::Federation, String> {
        let response: ApiResponse<palet_shared::Federation> =
            self.get_json(&format!("/admin/federations/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'une fédération — PUT /admin/federations/{id}
    pub async fn admin_update_federation(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateFederationRequest,
    ) -> Result<palet_shared::Federation, String> {
        let response: ApiResponse<palet_shared::Federation> = self
            .put_json(&format!("/admin/federations/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime une fédération — DELETE /admin/federations/{id}
    pub async fn admin_delete_federation(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .delete_json(&format!("/admin/federations/{id}"))
            .await?;
        Ok(response.data)
    }

    /// Liste toutes les divisions — GET /admin/divisions
    pub async fn admin_list_divisions(&self) -> Result<Vec<Division>, String> {
        let response: ApiResponse<Vec<Division>> = self.get_json("/admin/divisions").await?;
        Ok(response.data)
    }

    /// Crée une division — POST /admin/divisions
    pub async fn admin_create_division(
        &self,
        request: &palet_shared::CreateDivisionRequest,
    ) -> Result<Division, String> {
        let response: ApiResponse<Division> = self.post_json("/admin/divisions", request).await?;
        Ok(response.data)
    }

    /// Détail d'une division — GET /admin/divisions/{id}
    pub async fn admin_get_division(&self, id: uuid::Uuid) -> Result<Division, String> {
        let response: ApiResponse<Division> =
            self.get_json(&format!("/admin/divisions/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'une division — PUT /admin/divisions/{id}
    pub async fn admin_update_division(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateDivisionRequest,
    ) -> Result<Division, String> {
        let response: ApiResponse<Division> = self
            .put_json(&format!("/admin/divisions/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime une division — DELETE /admin/divisions/{id}
    pub async fn admin_delete_division(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> =
            self.delete_json(&format!("/admin/divisions/{id}")).await?;
        Ok(response.data)
    }

    /// Liste tous les joueurs — GET /admin/joueurs
    pub async fn admin_list_players(&self) -> Result<Vec<Player>, String> {
        let response: ApiResponse<Vec<Player>> = self.get_json("/admin/joueurs").await?;
        Ok(response.data)
    }

    /// Crée un joueur — POST /admin/joueurs
    pub async fn admin_create_player(
        &self,
        request: &palet_shared::CreatePlayerRequest,
    ) -> Result<Player, String> {
        let response: ApiResponse<Player> = self.post_json("/admin/joueurs", request).await?;
        Ok(response.data)
    }

    /// Détail d'un joueur — GET /admin/joueurs/{id}
    pub async fn admin_get_player(&self, id: uuid::Uuid) -> Result<Player, String> {
        let response: ApiResponse<Player> = self.get_json(&format!("/admin/joueurs/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour complète d'un joueur — PUT /admin/joueurs/{id}
    pub async fn admin_update_player(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::CreatePlayerRequest,
    ) -> Result<Player, String> {
        let response: ApiResponse<Player> = self
            .put_json(&format!("/admin/joueurs/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un joueur — DELETE /admin/joueurs/{id}
    pub async fn admin_delete_player(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/admin/joueurs/{id}")).await?;
        Ok(response.data)
    }

    /// Liste toutes les équipes — GET /admin/equipes
    pub async fn admin_list_teams(&self) -> Result<Vec<Team>, String> {
        let response: ApiResponse<Vec<Team>> = self.get_json("/admin/equipes").await?;
        Ok(response.data)
    }

    /// Crée une équipe — POST /admin/equipes
    pub async fn admin_create_team(
        &self,
        request: &palet_shared::CreateTeamRequest,
    ) -> Result<Team, String> {
        let response: ApiResponse<Team> = self.post_json("/admin/equipes", request).await?;
        Ok(response.data)
    }

    /// Détail d'une équipe — GET /admin/equipes/{id}
    pub async fn admin_get_team(&self, id: uuid::Uuid) -> Result<Team, String> {
        let response: ApiResponse<Team> = self.get_json(&format!("/admin/equipes/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'une équipe — PUT /admin/equipes/{id}
    pub async fn admin_update_team(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateTeamRequest,
    ) -> Result<Team, String> {
        let response: ApiResponse<Team> = self
            .put_json(&format!("/admin/equipes/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime une équipe — DELETE /admin/equipes/{id}
    pub async fn admin_delete_team(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/admin/equipes/{id}")).await?;
        Ok(response.data)
    }

    /// Liste toutes les compétitions (tournois/coupes) — GET /admin/competitions
    pub async fn admin_list_competitions(&self) -> Result<Vec<CompetitionEvent>, String> {
        let response: ApiResponse<Vec<CompetitionEvent>> =
            self.get_json("/admin/competitions").await?;
        Ok(response.data)
    }

    /// Crée une compétition — POST /admin/competitions
    pub async fn admin_create_competition(
        &self,
        request: &palet_shared::CreateCompetitionRequest,
    ) -> Result<CompetitionEvent, String> {
        let response: ApiResponse<CompetitionEvent> =
            self.post_json("/admin/competitions", request).await?;
        Ok(response.data)
    }

    /// Détail d'une compétition — GET /admin/competitions/{id}
    pub async fn admin_get_competition(&self, id: uuid::Uuid) -> Result<CompetitionEvent, String> {
        let response: ApiResponse<CompetitionEvent> =
            self.get_json(&format!("/admin/competitions/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'une compétition — PUT /admin/competitions/{id}
    pub async fn admin_update_competition(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateCompetitionRequest,
    ) -> Result<CompetitionEvent, String> {
        let response: ApiResponse<CompetitionEvent> = self
            .put_json(&format!("/admin/competitions/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime une compétition — DELETE /admin/competitions/{id}
    pub async fn admin_delete_competition(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .delete_json(&format!("/admin/competitions/{id}"))
            .await?;
        Ok(response.data)
    }

    /// Liste tous les championnats — GET /admin/championnats
    pub async fn admin_list_championships(&self) -> Result<Vec<Championship>, String> {
        let response: ApiResponse<Vec<Championship>> = self.get_json("/admin/championnats").await?;
        Ok(response.data)
    }

    /// Crée un championnat — POST /admin/championnats
    pub async fn admin_create_championship(
        &self,
        request: &palet_shared::CreateChampionshipRequest,
    ) -> Result<Championship, String> {
        let response: ApiResponse<Championship> =
            self.post_json("/admin/championnats", request).await?;
        Ok(response.data)
    }

    /// Détail d'un championnat — GET /admin/championnats/{id}
    pub async fn admin_get_championship(&self, id: uuid::Uuid) -> Result<Championship, String> {
        let response: ApiResponse<Championship> =
            self.get_json(&format!("/admin/championnats/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'un championnat — PUT /admin/championnats/{id}
    pub async fn admin_update_championship(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateChampionshipRequest,
    ) -> Result<Championship, String> {
        let response: ApiResponse<Championship> = self
            .put_json(&format!("/admin/championnats/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un championnat — DELETE /admin/championnats/{id}
    pub async fn admin_delete_championship(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self
            .delete_json(&format!("/admin/championnats/{id}"))
            .await?;
        Ok(response.data)
    }

    /// Liste tous les matchs — GET /admin/matchs
    pub async fn admin_list_matches(&self) -> Result<Vec<Match>, String> {
        let response: ApiResponse<Vec<Match>> = self.get_json("/admin/matchs").await?;
        Ok(response.data)
    }

    /// Crée un match — POST /admin/matchs
    pub async fn admin_create_match(
        &self,
        request: &palet_shared::CreateMatchRequest,
    ) -> Result<Match, String> {
        let response: ApiResponse<Match> = self.post_json("/admin/matchs", request).await?;
        Ok(response.data)
    }

    /// Détail d'un match — GET /admin/matchs/{id}
    pub async fn admin_get_match(&self, id: uuid::Uuid) -> Result<Match, String> {
        let response: ApiResponse<Match> = self.get_json(&format!("/admin/matchs/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'un match — PUT /admin/matchs/{id}
    pub async fn admin_update_match(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateMatchRequest,
    ) -> Result<Match, String> {
        let response: ApiResponse<Match> = self
            .put_json(&format!("/admin/matchs/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un match — DELETE /admin/matchs/{id}
    pub async fn admin_delete_match(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> = self.delete_json(&format!("/admin/matchs/{id}")).await?;
        Ok(response.data)
    }

    /// Liste tous les articles (brouillons compris) — GET /admin/actualites
    pub async fn admin_list_news(&self) -> Result<Vec<NewsArticle>, String> {
        let response: ApiResponse<Vec<NewsArticle>> = self.get_json("/admin/actualites").await?;
        Ok(response.data)
    }

    /// Crée un article — POST /admin/actualites
    pub async fn admin_create_news(
        &self,
        request: &palet_shared::CreateNewsRequest,
    ) -> Result<NewsArticle, String> {
        let response: ApiResponse<NewsArticle> =
            self.post_json("/admin/actualites", request).await?;
        Ok(response.data)
    }

    /// Détail d'un article — GET /admin/actualites/{id}
    pub async fn admin_get_news(&self, id: uuid::Uuid) -> Result<NewsArticle, String> {
        let response: ApiResponse<NewsArticle> =
            self.get_json(&format!("/admin/actualites/{id}")).await?;
        Ok(response.data)
    }

    /// Mise à jour d'un article — PUT /admin/actualites/{id}
    pub async fn admin_update_news(
        &self,
        id: uuid::Uuid,
        request: &palet_shared::UpdateNewsRequest,
    ) -> Result<NewsArticle, String> {
        let response: ApiResponse<NewsArticle> = self
            .put_json(&format!("/admin/actualites/{id}"), request)
            .await?;
        Ok(response.data)
    }

    /// Supprime un article — DELETE /admin/actualites/{id}
    pub async fn admin_delete_news(&self, id: uuid::Uuid) -> Result<bool, String> {
        let response: ApiResponse<bool> =
            self.delete_json(&format!("/admin/actualites/{id}")).await?;
        Ok(response.data)
    }
}

// ============================================
// SESSION (localStorage)
// ============================================

const KEY_ACCESS: &str = "palet.access_token";
const KEY_REFRESH: &str = "palet.refresh_token";
const KEY_USER: &str = "palet.user";

fn local_storage() -> Option<web_sys::Storage> {
    // Hors WASM (tests natifs), il n'y a pas de fenêtre : pas de localStorage.
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.local_storage().ok().flatten())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Access token stocké (None si déconnecté)
pub fn stored_access_token() -> Option<String> {
    local_storage().and_then(|s| s.get_item(KEY_ACCESS).ok().flatten())
}

pub fn stored_refresh_token() -> Option<String> {
    local_storage().and_then(|s| s.get_item(KEY_REFRESH).ok().flatten())
}

pub fn stored_user() -> Option<UserProfile> {
    local_storage()
        .and_then(|s| s.get_item(KEY_USER).ok().flatten())
        .and_then(|json| serde_json::from_str::<UserProfile>(&json).ok())
}

/// Persiste la session après login/register/refresh
pub fn save_session(token: &AuthToken, user: &UserProfile) {
    if let Some(s) = local_storage() {
        let _ = s.set_item(KEY_ACCESS, &token.access_token);
        let _ = s.set_item(KEY_REFRESH, &token.refresh_token);
        if let Ok(json) = serde_json::to_string(user) {
            let _ = s.set_item(KEY_USER, &json);
        }
    }
}

/// Persiste uniquement le profil utilisateur (resync `/auth/me` sans re-login).
pub fn save_user(user: &UserProfile) {
    if let Some(s) = local_storage() {
        if let Ok(json) = serde_json::to_string(user) {
            let _ = s.set_item(KEY_USER, &json);
        }
    }
}

/// Supprime la session (logout)
pub fn clear_session() {
    if let Some(s) = local_storage() {
        let _ = s.remove_item(KEY_ACCESS);
        let _ = s.remove_item(KEY_REFRESH);
        let _ = s.remove_item(KEY_USER);
    }
}

/// Percent-encode a path/query segment (UTF-8), e.g. "Deux-Sèvres".
///
/// Pure Rust so it is unit-testable outside the browser (unlike
/// `js_sys::encode_uri_component`).
pub fn url_encode(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for b in segment.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {

    use super::*;

    /// Issue #38 : le message d'erreur affiché à l'utilisateur doit être le
    /// `message` métier de l'ApiResponse — jamais "HTTP 401 for <url>: <json brut>".
    #[test]
    fn erreur_api_extrait_le_message_metier_sans_fuite() {
        let body = r#"{"data":null,"message":"Identifiants invalides","success":false}"#;
        let msg = api_error_message(401, body);
        assert_eq!(msg, "Identifiants invalides");
        assert!(!msg.contains("HTTP"), "{msg}");
        assert!(!msg.contains("localhost"), "{msg}");
    }

    #[test]
    fn erreur_api_409_register_extrait_le_message_metier() {
        let body =
            r#"{"data":null,"message":"Un compte existe déjà pour cet email","success":false}"#;
        assert_eq!(
            api_error_message(409, body),
            "Un compte existe déjà pour cet email"
        );
    }

    #[test]
    fn erreur_api_body_non_json_ou_sans_message_renvoie_un_fallback_generique() {
        assert_eq!(
            api_error_message(502, "<html>Bad Gateway</html>"),
            "Erreur inattendue (HTTP 502)"
        );
        assert_eq!(
            api_error_message(400, r#"{"data":null,"message":null,"success":false}"#),
            "Erreur inattendue (HTTP 400)"
        );
        // un body "success": true n'est pas une erreur -> fallback aussi
        assert_eq!(
            api_error_message(500, r#"{"data":{},"message":"x","success":true}"#),
            "Erreur inattendue (HTTP 500)"
        );
    }

    use palet_shared::MatchStatus;

    /// Sample shaped exactly like `GET /matchs/status/in_progress`
    /// (Actix handler wraps everything in `ApiResponse`).
    #[test]
    fn parses_match_list_response() {
        let body = r#"{
            "data": [
                {
                    "id": "9b2c0f62-7c4e-4b1a-9f3a-2f0d1c8a5e11",
                    "competition_id": "11111111-1111-1111-1111-111111111111",
                    "competition_type": "championship",
                    "journee": 12,
                    "phase": "Finale",
                    "round": null,
                    "team1_id": "22222222-2222-2222-2222-222222222222",
                    "team2_id": "33333333-3333-3333-3333-333333333333",
                    "team1_score": 72,
                    "team2_score": 68,
                    "winner": null,
                    "manches": null,
                    "best_of": 13,
                    "current_manche": 24,
                    "current_scores": {"team1": 72, "team2": 68, "manche": 24},
                    "status": "in_progress",
                    "verified": false,
                    "verified_by": null,
                    "verified_at": null,
                    "date": "2025-06-14T13:00:00Z",
                    "time": "15h00",
                    "location": "Terrain clos de La Roche-sur-Yon",
                    "duration": null,
                    "created_at": "2025-06-01T10:00:00Z",
                    "updated_at": "2025-06-14T16:00:00Z",
                    "started_at": "2025-06-14T15:00:00Z",
                    "ended_at": null
                }
            ],
            "message": "Matchs retrieved successfully",
            "success": true
        }"#;

        let parsed: ApiResponse<Vec<Match>> = serde_json::from_str(body).expect("decode");
        assert!(parsed.success);
        assert_eq!(parsed.data.len(), 1);
        let m = &parsed.data[0];
        assert_eq!(m.status, MatchStatus::InProgress);
        assert_eq!(m.current_scores.as_ref().unwrap().team1, 72);
        assert_eq!(m.journee, Some(12));
    }

    /// Sample shaped like `GET /clubs` (`ApiResponse<PaginatedResponse<Club>>`).
    #[test]
    fn parses_paginated_club_response() {
        let body = r#"{
            "data": {
                "data": [
                    {
                        "id": "22222222-2222-2222-2222-222222222222",
                        "name": "La Roche-sur-Yon Palet Club",
                        "nickname": null,
                        "code": "LRY",
                        "logo": null,
                        "address": null,
                        "city": "La Roche-sur-Yon",
                        "postal_code": "85000",
                        "league": "Vendée",
                        "division": "D1",
                        "status": "active",
                        "players_count": 42,
                        "teams_count": 3,
                        "contact_email": null,
                        "contact_phone": null,
                        "website": null,
                        "social": {"facebook": null, "twitter": null, "instagram": null},
                        "created_at": "2024-09-01T10:00:00Z",
                        "updated_at": "2025-01-01T10:00:00Z"
                    }
                ],
                "pagination": {
                    "current": 1, "total": 1, "page_size": 1,
                    "total_items": 1, "has_next": false, "has_previous": false
                }
            },
            "message": "Clubs retrieved successfully",
            "success": true
        }"#;

        let parsed: ApiResponse<PaginatedResponse<Club>> =
            serde_json::from_str(body).expect("decode");
        assert_eq!(parsed.data.data.len(), 1);
        assert_eq!(parsed.data.data[0].city, "La Roche-sur-Yon");
    }

    /// Sample shaped exactly like `GET /divisions?league=Deux-Sèvres`.
    #[test]
    fn parses_division_list_response() {
        let body = r#"{
            "data": [
                {
                    "id": "185420b2-3a6a-4d2a-acea-53f98733eee6",
                    "name": "D1",
                    "league": "Deux-Sèvres",
                    "season": "2026-2027",
                    "position": 1,
                    "created_at": "2026-11-08T14:14:57.919667Z",
                    "updated_at": "2026-11-08T14:14:57.919667Z"
                },
                {
                    "id": "ff889101-9233-4f52-a032-ba486da2d62e",
                    "name": "D2",
                    "league": "Deux-Sèvres",
                    "season": "2026-2027",
                    "position": 2,
                    "created_at": "2026-11-08T14:14:57.943486Z",
                    "updated_at": "2026-11-08T14:14:57.943486Z"
                }
            ],
            "message": "Divisions retrieved successfully",
            "success": true
        }"#;

        let parsed: ApiResponse<Vec<Division>> = serde_json::from_str(body).expect("decode");
        assert!(parsed.success);
        assert_eq!(parsed.data.len(), 2);
        assert_eq!(parsed.data[0].name, "D1");
        assert_eq!(parsed.data[1].position, 2);
        assert_eq!(parsed.data[0].league, "Deux-Sèvres");
    }

    #[test]
    fn url_encode_percent_encodes_non_ascii() {
        assert_eq!(url_encode("Deux-Sèvres"), "Deux-S%C3%A8vres");
        assert_eq!(url_encode("D1"), "D1");
    }
}
