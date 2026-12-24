//! Database module for Palet Vendéen backend
//!
//! This module provides database connection management and error handling.

use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;

// Re-export repositories
pub use crate::repositories::{
    availability_repository::{AvailabilityRepository, PostgresAvailabilityRepository},
    championship_repository::{ChampionshipRepository, PostgresChampionshipRepository},
    club_repository::{ClubRepository, PostgresClubRepository},
    competition_repository::{CompetitionRepository, PostgresCompetitionRepository},
    division_repository::{DivisionRepository, PostgresDivisionRepository},
    federation_repository::{FederationRepository, PostgresFederationRepository},
    match_repository::{MatchRepository, PostgresMatchRepository},
    match_sheet_repository::{MatchSheetRepository, PostgresMatchSheetRepository},
    news_repository::{NewsRepository, PostgresNewsRepository},
    notification_repository::{NotificationRepository, PostgresNotificationRepository},
    player_repository::{PlayerRepository, PostgresPlayerRepository},
    team_repository::{PostgresTeamRepository, TeamRepository},
    user_repository::{PostgresUserRepository, UserRepository},
};

// ============================================
// DATABASE ERROR
// ============================================

/// Error type for database operations
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Query error: {0}")]
    QueryError(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Validation error: {0}")]
    ValidationError(String),
    #[error("Protocol error: {0}")]
    ProtocolError(String),

    #[error("Migration error: {0}")]
    MigrationError(String),

    #[error("Pool error: {0}")]
    PoolError(String),
}

impl From<sqlx::Error> for DatabaseError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            // Issue #36 : un fetch_one sans ligne (garde de statut) ne doit
            // pas exposer le message SQLx brut au client.
            sqlx::Error::RowNotFound => DatabaseError::NotFound(
                "Ressource introuvable (aucune ligne retournée)".to_string(),
            ),
            sqlx::Error::Database(err) => match err.code().as_deref() {
                // Issue #40 : 23505 (unicité) -> 409 Conflict, sans fuiter le
                // détail SQL. Issue #51 : 23503 (clé étrangère) -> 409 Conflict
                // aussi (et non 404 « Référence introuvable », trompeur sur une
                // suppression bloquée par des ressources liées).
                Some("23505") => DatabaseError::Conflict(
                    "Ressource déjà existante (contrainte d'unicité)".to_string(),
                ),
                Some("23503") => DatabaseError::Conflict(
                    "Opération impossible : des ressources liées existent (clé étrangère)"
                        .to_string(),
                ),
                _ => DatabaseError::QueryError(err.to_string()),
            },
            sqlx::Error::Io(err) => DatabaseError::ConnectionError(err.to_string()),
            sqlx::Error::PoolTimedOut => {
                DatabaseError::PoolError("Connection pool timed out".to_string())
            }
            sqlx::Error::PoolClosed => {
                DatabaseError::PoolError("Connection pool closed".to_string())
            }
            _ => DatabaseError::QueryError(error.to_string()),
        }
    }
}

impl From<String> for DatabaseError {
    fn from(error: String) -> Self {
        DatabaseError::QueryError(error)
    }
}

// ============================================
// DATABASE WRAPPER
// ============================================

/// Database wrapper for managing PostgreSQL connections and providing repository access
#[derive(Clone)]
pub struct Database {
    pool: Arc<PgPool>,
    pub matches: Arc<dyn MatchRepository + Send + Sync>,
    pub match_sheets: Arc<dyn MatchSheetRepository + Send + Sync>,
    pub championships: Arc<dyn ChampionshipRepository + Send + Sync>,
    pub clubs: Arc<dyn ClubRepository + Send + Sync>,
    pub players: Arc<dyn PlayerRepository + Send + Sync>,
    pub teams: Arc<dyn TeamRepository + Send + Sync>,
    pub divisions: Arc<dyn DivisionRepository + Send + Sync>,
    pub federations: Arc<dyn FederationRepository + Send + Sync>,
    pub users: Arc<dyn UserRepository + Send + Sync>,
    pub competitions: Arc<dyn CompetitionRepository + Send + Sync>,
    pub news: Arc<dyn NewsRepository + Send + Sync>,
    pub disponibilites: Arc<dyn AvailabilityRepository + Send + Sync>,
    pub notifications: Arc<dyn NotificationRepository + Send + Sync>,
}

impl Database {
    /// Create a new Database instance with all repositories
    pub fn new(pool: PgPool) -> Self {
        let pool = Arc::new(pool);

        Self {
            pool: pool.clone(),
            matches: Arc::new(PostgresMatchRepository::new(pool.clone())),
            match_sheets: Arc::new(PostgresMatchSheetRepository::new(pool.clone())),
            championships: Arc::new(PostgresChampionshipRepository::new(pool.clone())),
            clubs: Arc::new(PostgresClubRepository::new(pool.clone())),
            players: Arc::new(PostgresPlayerRepository::new(pool.clone())),
            teams: Arc::new(PostgresTeamRepository::new(pool.clone())),
            divisions: Arc::new(PostgresDivisionRepository::new(pool.clone())),
            federations: Arc::new(PostgresFederationRepository::new(pool.clone())),
            users: Arc::new(PostgresUserRepository::new(pool.clone())),
            competitions: Arc::new(PostgresCompetitionRepository::new(pool.clone())),
            news: Arc::new(PostgresNewsRepository::new(pool.clone())),
            disponibilites: Arc::new(PostgresAvailabilityRepository::new(pool.clone())),
            notifications: Arc::new(PostgresNotificationRepository::new(pool.clone())),
        }
    }

    /// Get the connection pool
    pub fn pool(&self) -> Arc<PgPool> {
        self.pool.clone()
    }

    /// Check database connection
    pub async fn check_connection(&self) -> Result<bool, DatabaseError> {
        // `SELECT 1` renvoie un INT4 en PostgreSQL, que sqlx refuse de décoder
        // en i64 : il faut caster explicitement en bigint.
        let row = sqlx::query_scalar::<_, i64>("SELECT 1::bigint")
            .fetch_one(&*self.pool)
            .await;

        match row {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Apply SQL migrations from `./migrations` (sqlx::migrate!).
    ///
    /// In docker dev, the database is pre-seeded by dev-data/init-db.sh which
    /// loads the 0001 baseline itself: in that case the baseline is marked as
    /// already applied in `_sqlx_migrations` (with its real checksum) before
    /// running the migrator, so only the following migrations are executed.
    pub async fn initialize(&self) -> Result<(), DatabaseError> {
        adopt_seeded_baseline(&self.pool).await?;
        sqlx::migrate!("./migrations")
            .run(&*self.pool)
            .await
            .map_err(|e| DatabaseError::MigrationError(e.to_string()))?;
        Ok(())
    }

    /// Get database version
    pub async fn get_version(&self) -> Result<String, DatabaseError> {
        let version = sqlx::query_scalar::<_, String>("SELECT version()")
            .fetch_one(&*self.pool)
            .await?;
        Ok(version)
    }
}

// ============================================
// DATABASE INITIALIZATION
// ============================================

/// Mark migration 0001 (baseline) as applied when the database was pre-seeded
/// outside sqlx (docker-entrypoint-initdb.d loading 0001_baseline.sql directly):
/// the `clubs` table exists but `_sqlx_migrations` does not.
async fn adopt_seeded_baseline(pool: &PgPool) -> Result<(), DatabaseError> {
    let seeded: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (
               SELECT 1 FROM information_schema.tables
               WHERE table_schema = 'public' AND table_name = 'clubs'
           ) AND NOT EXISTS (
               SELECT 1 FROM information_schema.tables
               WHERE table_schema = 'public' AND table_name = '_sqlx_migrations'
           )"#,
    )
    .fetch_one(pool)
    .await?;
    if !seeded {
        return Ok(());
    }
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS _sqlx_migrations (
            version BIGINT PRIMARY KEY,
            description TEXT NOT NULL,
            installed_on TIMESTAMPTZ NOT NULL DEFAULT now(),
            success BOOLEAN NOT NULL,
            checksum BYTEA NOT NULL,
            execution_time BIGINT NOT NULL
        )"#,
    )
    .execute(pool)
    .await?;
    let migrator = sqlx::migrate!("./migrations");
    if let Some(baseline) = migrator.migrations.iter().find(|m| m.version == 1) {
        sqlx::query(
            r#"INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
               VALUES ($1, $2, true, $3, 0)
               ON CONFLICT (version) DO NOTHING"#,
        )
        .bind(baseline.version)
        .bind(&baseline.description)
        .bind(&baseline.checksum[..])
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Email du compte super admin créé par défaut dans les migrations
/// (`0011_seed_superadmin.sql`).
pub const DEFAULT_SUPERADMIN_EMAIL: &str = "superadmin@palet-vendeen.fr";

/// Applique les seeds de dev (fichiers SQL du dossier `seed_dir`) si aucun
/// compte de démo n'existe. Le super admin par défaut (migration 0011) ne
/// bloque pas le seed. Appelé après les migrations, uniquement si `seed_dir`
/// est non vide et l'environnement n'est pas "production" (voir main.rs).
pub async fn seed_dev_data(pool: &PgPool, seed_dir: &str) -> Result<(), DatabaseError> {
    if seed_dir.is_empty() {
        return Ok(());
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE email <> $1")
        .bind(DEFAULT_SUPERADMIN_EMAIL)
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }
    // Ordre dépendant des FK (issue #55) : joueurs/équipes d'abord, puis les
    // matchs et classements qui les référencent (migration 0015 pose les FK).
    const SEED_FILES: [&str; 8] = [
        "players.sql",
        "teams.sql",
        "team_players.sql",
        "matches.sql",
        "championship_classifications.sql",
        "users_seed.sql",
        "news.sql",
        "competitions.sql",
    ];
    for name in SEED_FILES {
        let path = format!("{seed_dir}/{name}");
        let content = std::fs::read_to_string(&path)
            .map_err(|e| DatabaseError::MigrationError(format!("lecture de {path}: {e}")))?;
        let cleaned = content
            .lines()
            // Ignore les méta-commandes psql (\restrict…) et le
            // set_config('search_path', '', false) des dumps pg_dump :
            // exécuté hors transaction via raw_sql, il casserait le
            // search_path de la connexion du pool (issue #55).
            .filter(|l| {
                let t = l.trim_start();
                !t.starts_with('\\') && !t.contains("set_config('search_path'")
            })
            .collect::<Vec<_>>()
            .join("\n");
        sqlx::raw_sql(sqlx::AssertSqlSafe(cleaned))
            .execute(pool)
            .await
            .map_err(|e| DatabaseError::MigrationError(format!("seed {name}: {e}")))?;
        log::info!("seed appliqué: {name}");
    }
    Ok(())
}

/// Initialize database connection pool from URL
pub async fn create_pool(database_url: &str) -> Result<PgPool, DatabaseError> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(30))
        .connect(database_url)
        .await
        .map_err(|e| DatabaseError::ConnectionError(e.to_string()))
}

/// Initialize database with all repositories
pub async fn initialize_database(database_url: &str) -> Result<Database, DatabaseError> {
    let pool = create_pool(database_url).await?;
    let database = Database::new(pool);
    database.initialize().await?;
    Ok(database)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `check_connection` doit renvoyer `Ok(true)` quand la base répond.
    ///
    /// Sans base disponible (CI), le test est ignoré. Avec une base réelle
    /// (docker compose up db), il attrape une régression de type SQL : un
    /// littéral `SELECT 1` est un INT4 en PostgreSQL, illisible en `i64` par
    /// sqlx — d'où le `::bigint` dans la requête.
    #[tokio::test]
    async fn check_connection_renvoie_true_avec_une_base_reelle() {
        let url = std::env::var("PALET__DATABASE_URL")
            .unwrap_or_else(|_| "postgres://palet:palet@localhost:5432/palet".to_string());
        let Ok(pool) = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(std::time::Duration::from_secs(2))
            .connect(&url)
            .await
        else {
            eprintln!("base de test indisponible, test ignoré");
            return;
        };
        let db = Database::new(pool);
        assert!(db.check_connection().await.expect("check_connection"));
    }

    #[tokio::test]
    async fn test_database_error_conversions() {
        // Test String to DatabaseError conversion
        let error = DatabaseError::from("test error".to_string());
        assert!(matches!(error, DatabaseError::QueryError(_)));

        // Test sqlx::Error to DatabaseError conversion
        let sqlx_error = sqlx::Error::Io(std::io::Error::other("database error"));
        let error = DatabaseError::from(sqlx_error);
        assert!(matches!(error, DatabaseError::ConnectionError(_)));
    }

    /// Faux erreur DB SQLx avec un code SQLSTATE (pour tester le mapping).
    #[derive(Debug)]
    struct FakeDbError {
        code: &'static str,
        msg: &'static str,
    }
    impl std::fmt::Display for FakeDbError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.msg)
        }
    }
    impl std::error::Error for FakeDbError {}
    impl sqlx::error::DatabaseError for FakeDbError {
        fn message(&self) -> &str {
            self.msg
        }
        fn code(&self) -> Option<std::borrow::Cow<'_, str>> {
            Some(self.code.into())
        }
        fn kind(&self) -> sqlx::error::ErrorKind {
            sqlx::error::ErrorKind::UniqueViolation
        }
        fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
            self
        }
        fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
            self
        }
        fn into_error(self: Box<Self>) -> Box<dyn std::error::Error + Send + Sync + 'static> {
            self
        }
    }

    /// Issue #40 : violation d'unicité (23505) -> Conflict (409), pas un 500.
    #[test]
    fn unique_violation_23505_est_mappee_sur_conflict() {
        let e = DatabaseError::from(sqlx::Error::Database(Box::new(FakeDbError {
            code: "23505",
            msg: "duplicate key value violates unique constraint \"team_players_pkey\"",
        })));
        assert!(matches!(e, DatabaseError::Conflict(_)), "{e:?}");
        let msg = e.to_string();
        assert!(
            !msg.contains("team_players_pkey"),
            "fuite du détail SQL : {msg}"
        );
    }

    /// Issue #51 : violation de clé étrangère (23503) -> Conflict (409),
    /// message générique sans le nom de la contrainte — un 404 « ressource
    /// introuvable » serait trompeur sur une suppression bloquée par des
    /// ressources liées.
    #[test]
    fn foreign_key_violation_23503_est_mappee_sur_conflict_sans_fuite() {
        let e = DatabaseError::from(sqlx::Error::Database(Box::new(FakeDbError {
            code: "23503",
            msg: "insert or update on table \"team_players\" violates foreign key constraint \"team_players_player_id_fkey\"",
        })));
        assert!(matches!(e, DatabaseError::Conflict(_)), "{e:?}");
        let msg = e.to_string();
        assert!(
            !msg.contains("team_players_player_id_fkey"),
            "fuite du détail SQL : {msg}"
        );
    }

    /// Issue #36 : un `fetch_one` qui ne retourne aucune ligne (garde de
    /// statut) ne doit JAMAIS fuiter le message SQLx brut
    /// ("no rows returned...") vers le client -> NotFound propre.
    #[test]
    fn row_not_found_est_mappe_sur_not_found_sans_fuite_sqlx() {
        let error = DatabaseError::from(sqlx::Error::RowNotFound);
        assert!(
            matches!(error, DatabaseError::NotFound(_)),
            "RowNotFound doit devenir NotFound, reçu : {error:?}"
        );
        let msg = error.to_string();
        assert!(!msg.contains("no rows returned"), "fuite SQLx : {msg}");
        assert!(!msg.contains("Query error"), "fuite SQLx : {msg}");
    }
}
