use super::*;
use actix_web::body::to_bytes;

/// Issue #36 : aucune branche de `db_error_response` ne doit contenir le
/// détail interne de la base ("Query error", "no rows returned").
#[actix_web::test]
async fn db_error_response_ne_fuit_pas_le_detail_sqlx() {
    let cases = [
        DatabaseError::NotFound("Match with id x not found".to_string()),
        DatabaseError::ValidationError("Seul un match programmé peut être démarré".to_string()),
        DatabaseError::Conflict("Ce joueur fait déjà partie de l'effectif".to_string()),
        DatabaseError::from(sqlx::Error::RowNotFound),
        DatabaseError::QueryError("Query error: no rows returned by a query...".to_string()),
    ];
    let attendu = [404, 400, 409, 404, 500];
    for (e, status) in cases.into_iter().zip(attendu) {
        let resp = db_error_response(e, "opération test");
        assert_eq!(resp.status().as_u16(), status);
        let body = to_bytes(resp.into_body()).await.unwrap();
        let texte = String::from_utf8_lossy(&body);
        assert!(!texte.contains("no rows returned"), "fuite SQLx : {texte}");
        assert!(!texte.contains("Query error"), "fuite SQLx : {texte}");
        assert!(
            texte.contains("\"success\":false"),
            "corps non conforme : {texte}"
        );
    }
}
