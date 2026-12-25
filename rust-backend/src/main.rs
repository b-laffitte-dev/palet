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
    config::load_config, db::Database, handlers::error, openapi::ApiDoc, routes, AppState,
};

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
            .configure(routes::configure_routes)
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
