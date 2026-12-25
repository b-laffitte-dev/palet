use super::*;
use sqlx::postgres::PgPoolOptions;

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
