//! Palet Vendéen Backend - Rust Implementation
//!
//! Main entry point for the Actix-web API server

use actix_cors::Cors;
use actix_web::{
    http::header, middleware, web, App, HttpRequest, HttpResponse, HttpServer, Responder,
};
use log::{error, info};
use palet_shared::ApiResponse;
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

// Import the library crate
use palet_backend::{
    config::load_config,
    db::Database,
    handlers::{
        admin_handler, auth_handler, availability_handler, championship_handler, club_handler,
        competition_handler, division_handler, error, health_handler, match_handler,
        match_sheet_handler, news_handler, notification_handler, player_handler, search_handler,
        stats_handler, superadmin_handler, team_handler,
    },
    AppState,
};

// OpenAPI documentation
#[derive(OpenApi)]
#[openapi(
    paths(
        health_handler::health_check,
        auth_handler::register,
        auth_handler::login,
        auth_handler::refresh,
        auth_handler::me,
        auth_handler::logout,
        admin_handler::list_users,
        admin_handler::update_user_role,
        admin_handler::update_user_status,
        superadmin_handler::admin_create_user,
        superadmin_handler::admin_get_user,
        superadmin_handler::admin_update_user,
        superadmin_handler::admin_delete_user,
        superadmin_handler::admin_list_clubs,
        superadmin_handler::admin_create_club,
        superadmin_handler::admin_get_club,
        superadmin_handler::admin_update_club,
        superadmin_handler::admin_delete_club,
        superadmin_handler::admin_list_federations,
        superadmin_handler::admin_create_federation,
        superadmin_handler::admin_get_federation,
        superadmin_handler::admin_update_federation,
        superadmin_handler::admin_delete_federation,
        superadmin_handler::admin_list_divisions,
        superadmin_handler::admin_create_division,
        superadmin_handler::admin_get_division,
        superadmin_handler::admin_update_division,
        superadmin_handler::admin_delete_division,
        superadmin_handler::admin_list_players,
        superadmin_handler::admin_create_player,
        superadmin_handler::admin_get_player,
        superadmin_handler::admin_update_player,
        superadmin_handler::admin_delete_player,
        superadmin_handler::admin_list_teams,
        superadmin_handler::admin_create_team,
        superadmin_handler::admin_get_team,
        superadmin_handler::admin_update_team,
        superadmin_handler::admin_delete_team,
        superadmin_handler::admin_list_competitions,
        superadmin_handler::admin_create_competition,
        superadmin_handler::admin_get_competition,
        superadmin_handler::admin_update_competition,
        superadmin_handler::admin_delete_competition,
        superadmin_handler::admin_list_championships,
        superadmin_handler::admin_create_championship,
        superadmin_handler::admin_get_championship,
        superadmin_handler::admin_update_championship,
        superadmin_handler::admin_delete_championship,
        superadmin_handler::admin_list_matches,
        superadmin_handler::admin_create_match,
        superadmin_handler::admin_get_match,
        superadmin_handler::admin_update_match,
        superadmin_handler::admin_delete_match,
        superadmin_handler::admin_list_news,
        superadmin_handler::admin_create_news,
        superadmin_handler::admin_get_news,
        superadmin_handler::admin_update_news,
        superadmin_handler::admin_delete_news,
        club_handler::get_clubs,
        club_handler::create_club,
        club_handler::get_club,
        club_handler::get_club_divisions,
        club_handler::get_club_division_assignments,
        club_handler::assign_division_to_club,
        club_handler::remove_division_from_club,
        match_handler::get_matches,
        match_handler::get_match,
        match_handler::get_matches_by_competition,
        match_handler::get_matches_by_status,
        match_handler::create_match,
        match_handler::update_match,
        match_handler::delete_match,
        match_handler::start_match,
        match_handler::complete_match,
        match_handler::add_manche,
        match_handler::verify_match,
        match_handler::unverify_match,
        match_sheet_handler::get_match_sheet,
        match_sheet_handler::upsert_match_sheet,
        match_sheet_handler::delete_match_sheet,
        availability_handler::get_dispos,
        availability_handler::set_dispo,
        search_handler::search,
        notification_handler::list_notifications,
        notification_handler::unread_count,
        notification_handler::mark_read,
        notification_handler::mark_all_read,
        stats_handler::player_stats,
        stats_handler::club_stats,
        stats_handler::competition_stats,
        championship_handler::get_championships,
        championship_handler::get_championship,
        championship_handler::get_championships_by_league,
        championship_handler::get_championships_by_season,
        championship_handler::create_championship,
        championship_handler::update_championship,
        championship_handler::delete_championship,
        championship_handler::start_championship,
        championship_handler::next_journee,
        championship_handler::get_championship_classification,
        championship_handler::update_championship_classification,
        division_handler::get_divisions,
        division_handler::get_division,
        division_handler::create_division,
        division_handler::delete_division,
        player_handler::get_players,
        player_handler::get_player,
        player_handler::create_player,
        player_handler::update_player,
        player_handler::delete_player,
        team_handler::get_teams,
        team_handler::get_team,
        team_handler::get_effectif,
        team_handler::create_team,
        team_handler::update_team,
        team_handler::delete_team,
        team_handler::add_team_member,
        team_handler::remove_team_member,
        competition_handler::get_competitions,
        competition_handler::get_competition,
        competition_handler::create_competition,
        competition_handler::update_competition,
        competition_handler::delete_competition,
        competition_handler::register_team,
        competition_handler::get_inscriptions,
        competition_handler::confirm_inscription,
        competition_handler::generer_calendrier,
        news_handler::get_actualites,
        news_handler::get_actualite,
        news_handler::create_actualite,
        news_handler::update_actualite,
        news_handler::delete_actualite,
    ),
    components(),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Auth", description = "Authentication endpoints (register, login, refresh, me, logout)"),
        (name = "Admin", description = "RBAC user management endpoints (super admin only)"),
        (name = "Clubs", description = "Club management endpoints"),
        (name = "Matchs", description = "Match management endpoints"),
        (name = "Championnats", description = "Championship management endpoints"),
        (name = "Divisions", description = "Departmental division management endpoints"),
        (name = "Joueurs", description = "Player management endpoints"),
        (name = "Equipes", description = "Team management endpoints"),
        (name = "Competitions", description = "Tournament/cup event endpoints and registrations"),
        (name = "Actualites", description = "News endpoints"),
    ),
    info(
        title = "Palet en Deux-Sèvres API",
        description = "API pour les joueurs, clubs et compétitions de palet en Deux-Sèvres (CDSMR 79)",
        version = "0.1.0",
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development"),
        (url = "https://api.palet-vendeen.fr", description = "Production"),
    ),
)]
struct ApiDoc;

/// Initialize database connection pool
async fn init_db(config: &palet_backend::AppConfig) -> Result<PgPool, sqlx::Error> {
    let db_url = &config.database_url;

    info!("Connecting to database: {}", db_url);

    PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .acquire_timeout(std::time::Duration::from_secs(config.db_timeout_secs))
        .connect(db_url)
        .await
}

/// CORS middleware configuration
fn configure_cors(config: &palet_backend::AppConfig) -> Cors {
    Cors::default()
        .allow_any_origin()
        .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS"])
        .allowed_headers(vec![
            header::AUTHORIZATION,
            header::ACCEPT,
            header::CONTENT_TYPE,
            header::ORIGIN,
        ])
        .expose_headers(vec![header::CONTENT_LENGTH])
        .max_age(config.cors_max_age as usize)
}

/// Error handler for 404 Not Found
async fn not_found_handler(req: HttpRequest) -> impl Responder {
    error!("Not Found: {}", req.uri());
    HttpResponse::NotFound().json(ApiResponse::<()> {
        data: (),
        message: Some(format!("Route {} not found", req.uri().path())),
        success: false,
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,actix_web=info"),
    )
    .init();

    info!("Starting Palet en Deux-Sèvres Backend...");

    // Load configuration
    let config = match load_config() {
        Ok(cfg) => cfg,
        Err(e) => {
            error!("Failed to load configuration: {:?}", e);
            std::process::exit(1);
        }
    };

    info!("Configuration loaded successfully");

    // Initialize database
    let pool = match init_db(&config).await {
        Ok(pool) => pool,
        Err(e) => {
            error!("Failed to connect to database: {:?}", e);
            std::process::exit(1);
        }
    };

    info!("Database connection established");

    // Create database wrapper
    let database = Database::new(pool.clone());
    if let Err(e) = database.initialize().await {
        // Fail-fast : démarrer sur un schéma incomplet produit des 500 en
        // cascade et fuit le verrou advisory de migration (qui bloque alors
        // tout second démarrage). Même traitement que la config ou la
        // connexion : on s'arrête nettement au lieu de servir du cassé.
        error!("Failed to initialize database schema: {:?}", e);
        std::process::exit(1);
    }
    if !config.seed_dir.is_empty() && config.environment != "production" {
        if let Err(e) = palet_backend::db::seed_dev_data(&pool, &config.seed_dir).await {
            error!("Failed to seed dev data: {:?}", e);
        }
    }
    let database = Arc::new(database);
    let app_config = Arc::new(config);

    // Build application state
    let app_state = AppState {
        db: database.clone(),
        config: app_config.clone(),
    };

    info!("App state initialized");

    // Build HTTP server
    let app_config_clone = app_config.clone();
    let server = HttpServer::new(move || {
        App::new()
            // App state
            .app_data(web::Data::new(app_state.clone()))
            // Erreurs d'extraction path/query en JSON ApiResponse (issue #36 :
            // un UUID malformé ne doit pas renvoyer le texte brut d'Actix)
            .app_data(web::PathConfig::default().error_handler(error::path_error_handler))
            .app_data(web::QueryConfig::default().error_handler(error::query_error_handler))
            // Middleware
            .wrap(configure_cors(&app_config_clone))
            .wrap(middleware::Logger::default())
            // Swagger UI for API documentation
            .service(SwaggerUi::new("/api-docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
            // Health check endpoint
            .route("/health", web::get().to(health_handler::health_check))
            // Auth endpoints (register/login/refresh publics, me/logout avec JWT)
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(auth_handler::register))
                    .route("/login", web::post().to(auth_handler::login))
                    .route("/refresh", web::post().to(auth_handler::refresh))
                    .route("/me", web::get().to(auth_handler::me))
                    .route("/logout", web::post().to(auth_handler::logout)),
            )
            // Espace super admin : RBAC (admin_handler) + CRUD complet de tous
            // les objets métier (superadmin_handler) — tout est SuperAdminUser.
            .service(
                web::scope("/admin")
                    // Utilisateurs : RBAC existant + CRUD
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
                    // Clubs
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
                    // Fédérations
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
                    // Divisions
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
                    // Joueurs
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
                    // Équipes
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
                    // Compétitions (tournois/coupes)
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
                    // Championnats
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
                    // Matchs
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
                    // Actualités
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
                    ),
            )
            // Club endpoints
            .service(
                web::scope("/clubs")
                    .route("", web::get().to(club_handler::get_clubs))
                    .route("", web::post().to(club_handler::create_club))
                    .route("/{id}", web::get().to(club_handler::get_club))
                    .route(
                        "/{id}/divisions",
                        web::get().to(club_handler::get_club_divisions),
                    )
                    .route(
                        "/{id}/divisions",
                        web::post().to(club_handler::assign_division_to_club),
                    )
                    .route(
                        "/{id}/divisions/assignments",
                        web::get().to(club_handler::get_club_division_assignments),
                    )
                    .route(
                        "/{id}/divisions/{division_id}",
                        web::delete().to(club_handler::remove_division_from_club),
                    ),
            )
            // Match endpoints
            .service(
                web::scope("/matchs")
                    .route("", web::get().to(match_handler::get_matches))
                    .route("", web::post().to(match_handler::create_match))
                    .route("/{id}", web::get().to(match_handler::get_match))
                    .route("/{id}", web::put().to(match_handler::update_match))
                    .route("/{id}", web::delete().to(match_handler::delete_match))
                    .route(
                        "/competition/{competition_id}",
                        web::get().to(match_handler::get_matches_by_competition),
                    )
                    .route(
                        "/status/{status}",
                        web::get().to(match_handler::get_matches_by_status),
                    )
                    .route("/{id}/start", web::post().to(match_handler::start_match))
                    .route(
                        "/{id}/complete",
                        web::post().to(match_handler::complete_match),
                    )
                    .route("/{id}/manche", web::post().to(match_handler::add_manche))
                    .route(
                        "/{id}/dispos",
                        web::get().to(availability_handler::get_dispos),
                    )
                    .route(
                        "/{id}/dispo",
                        web::post().to(availability_handler::set_dispo),
                    )
                    .route("/{id}/verify", web::post().to(match_handler::verify_match))
                    .route(
                        "/{id}/unverify",
                        web::post().to(match_handler::unverify_match),
                    )
                    .route(
                        "/{id}/feuille",
                        web::get().to(match_sheet_handler::get_match_sheet),
                    )
                    .route(
                        "/{id}/feuille",
                        web::put().to(match_sheet_handler::upsert_match_sheet),
                    )
                    .route(
                        "/{id}/feuille",
                        web::delete().to(match_sheet_handler::delete_match_sheet),
                    ),
            )
            // Recherche globale
            .service(web::scope("/recherche").route("", web::get().to(search_handler::search)))
            // Notifications (compte connecté)
            .service(
                web::scope("/notifications")
                    .route("", web::get().to(notification_handler::list_notifications))
                    .route("/count", web::get().to(notification_handler::unread_count))
                    .route("/{id}/lu", web::post().to(notification_handler::mark_read))
                    .route(
                        "/tout-lu",
                        web::post().to(notification_handler::mark_all_read),
                    ),
            )
            // Statistiques (analytics)
            .service(
                web::scope("/stats")
                    .route("/joueur/{id}", web::get().to(stats_handler::player_stats))
                    .route("/club/{id}", web::get().to(stats_handler::club_stats))
                    .route(
                        "/competition/{id}",
                        web::get().to(stats_handler::competition_stats),
                    ),
            )
            // Championship endpoints
            .service(
                web::scope("/championnats")
                    .route("", web::get().to(championship_handler::get_championships))
                    .route(
                        "",
                        web::post().to(championship_handler::create_championship),
                    )
                    .route(
                        "/{id}",
                        web::get().to(championship_handler::get_championship),
                    )
                    .route(
                        "/{id}",
                        web::put().to(championship_handler::update_championship),
                    )
                    .route(
                        "/{id}",
                        web::delete().to(championship_handler::delete_championship),
                    )
                    .route(
                        "/league/{league}",
                        web::get().to(championship_handler::get_championships_by_league),
                    )
                    .route(
                        "/season/{season}",
                        web::get().to(championship_handler::get_championships_by_season),
                    )
                    .route(
                        "/{id}/start",
                        web::post().to(championship_handler::start_championship),
                    )
                    .route(
                        "/{id}/next-journee",
                        web::post().to(championship_handler::next_journee),
                    )
                    .route(
                        "/{id}/classification",
                        web::get().to(championship_handler::get_championship_classification),
                    )
                    .route(
                        "/{id}/classification",
                        web::put().to(championship_handler::update_championship_classification),
                    ),
            )
            // Player endpoints
            .service(
                web::scope("/joueurs")
                    .route("", web::get().to(player_handler::get_players))
                    .route("", web::post().to(player_handler::create_player))
                    .route("/{id}", web::get().to(player_handler::get_player))
                    .route("/{id}", web::put().to(player_handler::update_player))
                    .route("/{id}", web::delete().to(player_handler::delete_player)),
            )
            // Team endpoints
            .service(
                web::scope("/equipes")
                    .route("", web::get().to(team_handler::get_teams))
                    .route("", web::post().to(team_handler::create_team))
                    .route("/{id}", web::get().to(team_handler::get_team))
                    .route("/{id}", web::put().to(team_handler::update_team))
                    .route("/{id}", web::delete().to(team_handler::delete_team))
                    .route("/{id}/effectif", web::get().to(team_handler::get_effectif))
                    .route(
                        "/{id}/joueurs",
                        web::post().to(team_handler::add_team_member),
                    )
                    .route(
                        "/{id}/joueurs/{player_id}",
                        web::delete().to(team_handler::remove_team_member),
                    ),
            )
            // Competition (tournoi/coupe/open) endpoints
            .service(
                web::scope("/competitions")
                    .route("", web::get().to(competition_handler::get_competitions))
                    .route("", web::post().to(competition_handler::create_competition))
                    .route("/{id}", web::get().to(competition_handler::get_competition))
                    .route(
                        "/{id}",
                        web::put().to(competition_handler::update_competition),
                    )
                    .route(
                        "/{id}",
                        web::delete().to(competition_handler::delete_competition),
                    )
                    .route(
                        "/{id}/inscrire",
                        web::post().to(competition_handler::register_team),
                    )
                    .route(
                        "/{id}/inscriptions",
                        web::get().to(competition_handler::get_inscriptions),
                    )
                    .route(
                        "/{id}/inscriptions/{team_id}/confirmer",
                        web::post().to(competition_handler::confirm_inscription),
                    )
                    .route(
                        "/{id}/generer",
                        web::post().to(competition_handler::generer_calendrier),
                    ),
            )
            // News endpoints
            .service(
                web::scope("/actualites")
                    .route("", web::get().to(news_handler::get_actualites))
                    .route("", web::post().to(news_handler::create_actualite))
                    .route("/{id}", web::get().to(news_handler::get_actualite))
                    .route("/{id}", web::put().to(news_handler::update_actualite))
                    .route("/{id}", web::delete().to(news_handler::delete_actualite)),
            )
            // Division endpoints (espace fédéral)
            .service(
                web::scope("/divisions")
                    .route("", web::get().to(division_handler::get_divisions))
                    .route("", web::post().to(division_handler::create_division))
                    .route("/{id}", web::get().to(division_handler::get_division))
                    .route("/{id}", web::delete().to(division_handler::delete_division)),
            )
            // Default service for unmatched routes
            .default_service(web::route().to(not_found_handler))
    });

    // Start server
    let port = app_config.port;
    let host = app_config.host.clone();

    info!("Starting server on {}:{}", host, port);

    server.bind((host, port))?.run().await.map_err(|e| {
        error!("Server error: {:?}", e);
        e
    })?;

    Ok(())
}
