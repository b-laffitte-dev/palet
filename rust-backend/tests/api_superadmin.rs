//! Tests d'intégration HTTP de l'espace super admin — CRUD complet des objets
//! métier sous `/admin/*` (skill rust-tdd). Repositories mockés en mémoire
//! (voir `common/mod.rs`), aucune base réelle.

mod common;

use actix_http::Request;
use actix_web::body::MessageBody;
use actix_web::dev::{Service, ServiceResponse};
use actix_web::http::Method;
use actix_web::test;
use common::{admin_app, harness, token_for};
use palet_backend::db::DatabaseError;
use serde_json::{json, Value};
use uuid::Uuid;

/// Appelle une route et retourne (status, body JSON).
async fn req<S, B>(
    app: &S,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (u16, Value)
where
    S: Service<Request, Response = ServiceResponse<B>, Error = actix_web::Error>,
    B: MessageBody,
{
    let mut builder = test::TestRequest::default().method(method).uri(path);
    if let Some(t) = token {
        builder = builder.insert_header(("Authorization", format!("Bearer {t}")));
    }
    let request = match body {
        Some(b) => builder.set_json(b).to_request(),
        None => builder.to_request(),
    };
    let response = test::call_service(app, request).await;
    let status = response.status().as_u16();
    let bytes = test::read_body(response).await;
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, parsed)
}

fn id_of(body: &Value) -> Uuid {
    Uuid::parse_str(body["data"]["id"].as_str().expect("id présent")).expect("uuid")
}

/// Toutes les routes `/admin/*` : 401 sans token, 403 avec un rôle
/// insuffisant, et les listes GET répondent 200 au super admin.
#[actix_web::test]
async fn rbac_toutes_les_routes_admin_sont_protegees() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);
    let fan = token_for(&h.fan);
    let id = Uuid::new_v4();

    let routes: Vec<(&str, String)> = vec![
        ("GET", "/admin/users".to_string()),
        ("POST", "/admin/users".to_string()),
        ("GET", format!("/admin/users/{id}")),
        ("PUT", format!("/admin/users/{id}")),
        ("DELETE", format!("/admin/users/{id}")),
        ("PATCH", format!("/admin/users/{id}/role")),
        ("PATCH", format!("/admin/users/{id}/status")),
        ("GET", "/admin/clubs".to_string()),
        ("POST", "/admin/clubs".to_string()),
        ("GET", format!("/admin/clubs/{id}")),
        ("PUT", format!("/admin/clubs/{id}")),
        ("DELETE", format!("/admin/clubs/{id}")),
        ("GET", "/admin/federations".to_string()),
        ("POST", "/admin/federations".to_string()),
        ("GET", format!("/admin/federations/{id}")),
        ("PUT", format!("/admin/federations/{id}")),
        ("DELETE", format!("/admin/federations/{id}")),
        ("GET", "/admin/divisions".to_string()),
        ("POST", "/admin/divisions".to_string()),
        ("GET", format!("/admin/divisions/{id}")),
        ("PUT", format!("/admin/divisions/{id}")),
        ("DELETE", format!("/admin/divisions/{id}")),
        ("GET", "/admin/joueurs".to_string()),
        ("POST", "/admin/joueurs".to_string()),
        ("GET", format!("/admin/joueurs/{id}")),
        ("PUT", format!("/admin/joueurs/{id}")),
        ("DELETE", format!("/admin/joueurs/{id}")),
        ("GET", "/admin/equipes".to_string()),
        ("POST", "/admin/equipes".to_string()),
        ("GET", format!("/admin/equipes/{id}")),
        ("PUT", format!("/admin/equipes/{id}")),
        ("DELETE", format!("/admin/equipes/{id}")),
        ("GET", "/admin/competitions".to_string()),
        ("POST", "/admin/competitions".to_string()),
        ("GET", format!("/admin/competitions/{id}")),
        ("PUT", format!("/admin/competitions/{id}")),
        ("DELETE", format!("/admin/competitions/{id}")),
        ("GET", "/admin/championnats".to_string()),
        ("POST", "/admin/championnats".to_string()),
        ("GET", format!("/admin/championnats/{id}")),
        ("PUT", format!("/admin/championnats/{id}")),
        ("DELETE", format!("/admin/championnats/{id}")),
        ("GET", "/admin/matchs".to_string()),
        ("POST", "/admin/matchs".to_string()),
        ("GET", format!("/admin/matchs/{id}")),
        ("PUT", format!("/admin/matchs/{id}")),
        ("DELETE", format!("/admin/matchs/{id}")),
        ("GET", "/admin/actualites".to_string()),
        ("POST", "/admin/actualites".to_string()),
        ("GET", format!("/admin/actualites/{id}")),
        ("PUT", format!("/admin/actualites/{id}")),
        ("DELETE", format!("/admin/actualites/{id}")),
    ];

    for (method, path) in &routes {
        let m = Method::from_bytes(method.as_bytes()).unwrap();
        let (status, _) = req(&app, m.clone(), path, None, Some(json!({}))).await;
        assert_eq!(status, 401, "{method} {path} sans token doit donner 401");
        let (status, _) = req(&app, m.clone(), path, Some(&fan), Some(json!({}))).await;
        assert_eq!(status, 403, "{method} {path} avec fan doit donner 403");
    }

    // Les listes GET répondent 200 + success au super admin.
    for path in [
        "/admin/users",
        "/admin/clubs",
        "/admin/federations",
        "/admin/divisions",
        "/admin/joueurs",
        "/admin/equipes",
        "/admin/competitions",
        "/admin/championnats",
        "/admin/matchs",
        "/admin/actualites",
    ] {
        let (status, body) = req(&app, Method::GET, path, Some(&sa), None).await;
        assert_eq!(status, 200, "GET {path} super admin");
        assert_eq!(body["success"], true, "GET {path}");
        assert!(body["data"].is_array(), "GET {path} data = liste");
    }
}

/// CRUD utilisateurs : création avec rôle choisi, unicité email, validations,
/// anti-verrouillage (jamais soi-même), suppression.
#[actix_web::test]
async fn crud_users_complet_et_regles_metier() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Création avec un rôle élevé (le super admin crée tous les types).
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/users",
        Some(&sa),
        Some(json!({
            "email": "  Federation@Example.FR ",
            "password": "Password123!",
            "first_name": "Fede",
            "last_name": "Ration",
            "role": "federation",
            "license_number": "FNSMR-42"
        })),
    )
    .await;
    assert_eq!(status, 201, "création 201 : {body}");
    assert_eq!(body["data"]["email"], "federation@example.fr");
    assert_eq!(body["data"]["role"], "federation");
    let new_id = id_of(&body);

    // Email déjà pris -> 409.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/users",
        Some(&sa),
        Some(json!({
            "email": "federation@example.fr",
            "password": "Password123!",
            "first_name": "A",
            "last_name": "B",
            "role": "fan"
        })),
    )
    .await;
    assert_eq!(status, 409);

    // Email invalide -> 400 ; mot de passe trop court -> 400.
    for bad in [
        json!({"email": "pas-un-email", "password": "Password123!", "first_name": "A", "last_name": "B", "role": "fan"}),
        json!({"email": "ok@example.fr", "password": "court", "first_name": "A", "last_name": "B", "role": "fan"}),
    ] {
        let (status, _) = req(&app, Method::POST, "/admin/users", Some(&sa), Some(bad)).await;
        assert_eq!(status, 400);
    }

    // club_id réservé au rôle club -> 400.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/users",
        Some(&sa),
        Some(json!({
            "email": "fan-club@example.fr",
            "password": "Password123!",
            "first_name": "A",
            "last_name": "B",
            "role": "fan",
            "club_id": Uuid::new_v4()
        })),
    )
    .await;
    assert_eq!(status, 400);

    // club_id avec rôle club mais club inconnu -> 404.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/users",
        Some(&sa),
        Some(json!({
            "email": "club@example.fr",
            "password": "Password123!",
            "first_name": "A",
            "last_name": "B",
            "role": "club",
            "club_id": Uuid::new_v4()
        })),
    )
    .await;
    assert_eq!(status, 404);

    // Lecture : liste, détail, 404.
    let (status, body) = req(&app, Method::GET, "/admin/users", Some(&sa), None).await;
    assert_eq!(status, 200);
    assert!(
        body["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["id"] == new_id.to_string()),
        "le nouveau compte est dans la liste"
    );
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/users/{new_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/users/{}", Uuid::new_v4()),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);

    // Mise à jour partielle.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{new_id}"),
        Some(&sa),
        Some(json!({"first_name": "NouveauPrenom", "status": "suspended"})),
    )
    .await;
    assert_eq!(status, 200, "PUT user : {body}");
    assert_eq!(body["data"]["first_name"], "NouveauPrenom");
    assert_eq!(body["data"]["status"], "suspended");

    // Anti-verrouillage : on ne peut pas changer son propre rôle/statut ni se supprimer.
    let sa_id = h.super_admin.id;
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{sa_id}"),
        Some(&sa),
        Some(json!({"role": "fan"})),
    )
    .await;
    assert_eq!(status, 403);
    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/users/{sa_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 403);

    // Suppression d'un autre compte -> 200, puis GET -> 404.
    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/users/{new_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/users/{new_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/users/{}", Uuid::new_v4()),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// PUT /admin/users/{id} : `club_id` n'a de sens que pour le rôle club.
/// Au lieu de refuser la requête (400), le backend force `club_id` à NULL
/// quand le rôle effectif n'est pas `club` : la modification passe quelle que
/// soit la combinaison envoyée, et un compte non-club ne garde jamais de
/// rattachement club (cohérent avec PATCH .../role, issue #33).
#[actix_web::test]
async fn put_user_club_id_efface_si_role_effectif_non_club() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Un club valide, puis un compte rôle club rattaché à ce club.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "Fede Test", "slug": ""})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let fed_id = id_of(&body);
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "Club Test",
            "code": "CTEST",
            "city": "Niort",
            "league_id": common::sample_league_id(),
            "division_ids": [],
            "federation_id": fed_id
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let club_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/users",
        Some(&sa),
        Some(json!({
            "email": "club-user@example.fr",
            "password": "Password123!",
            "first_name": "C",
            "last_name": "U",
            "role": "club",
            "club_id": club_id
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let user_id = id_of(&body);
    assert_eq!(body["data"]["club_id"], club_id.to_string());

    // 1) Rôle repassé à fan en envoyant quand même un club_id -> 200, club_id effacé.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"role": "fan", "club_id": club_id})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["role"], "fan");
    assert!(
        body["data"]["club_id"].is_null(),
        "club_id forcé à NULL : {body}"
    );

    // 2) Compte club : changement de rôle vers joueur sans toucher à club_id -> effacé aussi.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"role": "club", "club_id": club_id})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["club_id"], club_id.to_string());
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"role": "joueur"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["role"], "joueur");
    assert!(
        body["data"]["club_id"].is_null(),
        "club_id effacé au changement de rôle : {body}"
    );

    // 3) Rôle club + club_id inconnu -> toujours 404.
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"role": "club", "club_id": Uuid::new_v4()})),
    )
    .await;
    assert_eq!(status, 404);

    // 4) Rôle club + club_id valide -> posé (200).
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"role": "club", "club_id": club_id})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["club_id"], club_id.to_string());

    // 5) Effacement explicite (`club_id: null`) avec rôle club -> 200, club_id NULL.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/users/{user_id}"),
        Some(&sa),
        Some(json!({"club_id": null})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert!(body["data"]["club_id"].is_null());
}

/// CRUD fédérations (nouveau repository) : slug dérivé du nom, validations, 404.
#[actix_web::test]
async fn crud_federations_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "  Comité Départemental 79 ", "slug": ""})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["data"]["slug"], "comite-departemental-79");
    let fed_id = id_of(&body);

    // Nom vide -> 400.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "   ", "slug": "x"})),
    )
    .await;
    assert_eq!(status, 400);

    let (status, body) = req(&app, Method::GET, "/admin/federations", Some(&sa), None).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/federations/{fed_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/federations/{}", Uuid::new_v4()),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/federations/{fed_id}"),
        Some(&sa),
        Some(json!({"name": "CDSP 79", "description": "Commission 79"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["name"], "CDSP 79");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/federations/{fed_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/federations/{fed_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// CRUD clubs.
#[actix_web::test]
async fn crud_clubs_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Une fédération existante (issue #44 : fédération requise et persistée).
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "CDSMR 79", "slug": "cdsmr-79"})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let fed_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "La Roche Palet Club",
            "code": "LRPC",
            "city": "La Roche-sur-Yon",
            "league_id": common::sample_league_id(),
            "division_ids": [],
            "federation_id": fed_id
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let club_id = id_of(&body);
    // Issue #44 : la fédération est bien persistée et renvoyée par le GET.
    assert_eq!(body["data"]["federation_id"], fed_id.to_string());

    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        Some(json!({"name": "LRPC 85", "city": "La Roche"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["name"], "LRPC 85");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/clubs/{}", Uuid::new_v4()),
        Some(&sa),
        Some(json!({"name": "X"})),
    )
    .await;
    assert_eq!(status, 404);
}

/// Issue #44 : `federation_id` requis à la création (404 si fédération
/// inexistante), persisté, modifiable et remettable à NULL via PUT.
#[actix_web::test]
async fn club_federation_id_valide_persiste_et_404_si_inconnue() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // POST avec une fédération inexistante -> 404 (et non 201 silencieux).
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "Club Sans Fed",
            "code": "CSF",
            "city": "Niort",
            "league_id": common::sample_league_id(),
            "division_ids": [],
            "federation_id": Uuid::nil()
        })),
    )
    .await;
    assert_eq!(status, 404, "{body}");

    // Création d'une fédération puis d'un club rattaché -> 201 + persisté.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "FNSMR", "slug": "fnsmr"})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let fed_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "Niort Palet Club",
            "code": "NIO",
            "city": "Niort",
            "league_id": common::sample_league_id(),
            "division_ids": [],
            "federation_id": fed_id
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let club_id = id_of(&body);
    assert_eq!(body["data"]["federation_id"], fed_id.to_string());

    let (status, body) = req(
        &app,
        Method::GET,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["federation_id"], fed_id.to_string());

    // PUT avec fédération inexistante -> 404.
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        Some(json!({"federation_id": Uuid::nil()})),
    )
    .await;
    assert_eq!(status, 404);

    // PUT avec `federation_id: null` -> détachement (NULL), 200.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/clubs/{club_id}"),
        Some(&sa),
        Some(json!({"federation_id": null})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["federation_id"], Value::Null);
}

/// Issue #45 : deux clubs avec le même `code` -> le second est refusé 409.
#[actix_web::test]
async fn club_code_unique_409_si_doublon() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    let (_, fed_body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "CDSMR 79", "slug": "cdsmr-79"})),
    )
    .await;
    let fed_id = id_of(&fed_body);
    let club = |name: &str| {
        json!({
            "name": name, "code": "DUP", "city": "Niort",
            "league_id": common::sample_league_id(), "division_ids": [], "federation_id": fed_id
        })
    };

    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(club("Club A")),
    )
    .await;
    assert_eq!(status, 201);
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(club("Club B")),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert!(body["message"].as_str().unwrap().contains("DUP"), "{body}");
}

/// CRUD divisions (avec update, nouveau) : nom normalisé en majuscules.
#[actix_web::test]
async fn crud_divisions_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/divisions",
        Some(&sa),
        Some(
            json!({"name": " d3 ", "league_id": common::sample_league_id(), "season": "2026-2027"}),
        ),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["data"]["name"], "D3");
    let div_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/divisions/{div_id}"),
        Some(&sa),
        Some(json!({"name": "d4"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["name"], "D4");

    // Nom invalide -> 400.
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/divisions/{div_id}"),
        Some(&sa),
        Some(json!({"name": "D!"})),
    )
    .await;
    assert_eq!(status, 400);

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/divisions/{div_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/divisions/{div_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// CRUD joueurs et équipes (le joueur/équipe a besoin d'un club existant).
#[actix_web::test]
async fn crud_joueurs_et_equipes_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Pré-requis : une fédération (issue #44) puis un club.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "CDSMR 79", "slug": "cdsmr-79"})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let fed_id = id_of(&body);
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "Club Test", "code": "CT", "city": "Niort",
            "league_id": common::sample_league_id(), "division_ids": [], "federation_id": fed_id
        })),
    )
    .await;
    assert_eq!(status, 201);
    let club_id = id_of(&body);

    // Joueur avec club inconnu -> 404.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/joueurs",
        Some(&sa),
        Some(json!({
            "first_name": "Jean", "last_name": "Martin", "email": "jm@example.fr",
            "birth_date": "1995-05-10T00:00:00Z", "nationality": "Française",
            "dominant_hand": "right", "category": "senior",
            "club_id": Uuid::new_v4(), "license_number": "79-1", "license_date": null
        })),
    )
    .await;
    assert_eq!(status, 404);

    // Issue #46 : email invalide -> 400 (même avec un club valide).
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/joueurs",
        Some(&sa),
        Some(json!({
            "first_name": "Jean", "last_name": "Test", "email": "pas-un-email",
            "birth_date": "1990-05-05T00:00:00Z", "nationality": "FR",
            "dominant_hand": "right", "category": "senior",
            "club_id": club_id, "license_number": null, "license_date": null
        })),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert!(
        body["message"].as_str().unwrap().contains("email invalide"),
        "{body}"
    );

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/joueurs",
        Some(&sa),
        Some(json!({
            "first_name": "Jean", "last_name": "Martin", "email": "jm@example.fr",
            "birth_date": "1995-05-10T00:00:00Z", "nationality": "Française",
            "dominant_hand": "right", "category": "senior",
            "club_id": club_id, "license_number": "79-1", "license_date": null
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let player_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/joueurs/{player_id}"),
        Some(&sa),
        Some(json!({
            "first_name": "Jean-Michel", "last_name": "Martin", "email": "jm@example.fr",
            "birth_date": "1995-05-10T00:00:00Z", "nationality": "Française",
            "dominant_hand": "left", "category": "senior",
            "club_id": club_id, "license_number": "79-1", "license_date": null
        })),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["first_name"], "Jean-Michel");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/joueurs/{player_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);

    // Équipe.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/equipes",
        Some(&sa),
        Some(json!({"name": "Les Tontons", "club_id": club_id})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let team_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/equipes/{team_id}"),
        Some(&sa),
        Some(json!({"status": "disbanded"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["status"], "disbanded");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/equipes/{team_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/equipes/{team_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// CRUD compétitions (tournois) et championnats.
#[actix_web::test]
async fn crud_competitions_et_championnats_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);
    let organizer = h.super_admin.id;

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/competitions",
        Some(&sa),
        Some(json!({
            "name": "Open de Niort",
            "competition_type": "tournament",
            "category": "doublette",
            "material": "fonte",
            "season": "2026-2027",
            "format": "knockout",
            "registration_start": null,
            "registration_end": null,
            "start_date": null,
            "end_date": null,
            "max_teams": 16,
            "is_public": true,
            "organizer_id": organizer
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let comp_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/competitions/{comp_id}"),
        Some(&sa),
        Some(json!({
            "status": "registration",
            "location": "Niort",
            "registration_start": null,
            "registration_end": null,
            "start_date": null,
            "end_date": null
        })),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["status"], "registration");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/competitions/{comp_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);

    // Championnat.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/championnats",
        Some(&sa),
        Some(json!({
            "name": "Championnat D1 79",
            "season": "2026-2027",
            "league_id": common::sample_league_id(),
            "divisions": ["D1"],
            "total_journees": 10,
            "classification_rules": {"primary": "points", "secondary": "diff", "tertiary": "points_for"},
            "organizer_id": organizer
        })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let champ_id = id_of(&body);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/championnats/{champ_id}"),
        Some(&sa),
        Some(json!({"status": "in_progress"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["status"], "in_progress");

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/championnats/{champ_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/championnats/{champ_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// Issue #52 : les listes `/admin/*` rejettent `page`/`limit` invalides en
/// 400 (au lieu d'un 200 silencieux), comme les endpoints publics.
#[actix_web::test]
async fn listes_admin_rejettent_pagination_invalide() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    let routes = [
        "/admin/users",
        "/admin/clubs",
        "/admin/federations",
        "/admin/divisions",
        "/admin/joueurs",
        "/admin/equipes",
        "/admin/competitions",
        "/admin/championnats",
        "/admin/matchs",
        "/admin/actualites",
    ];
    for route in routes {
        for query in ["page=abc", "page=0", "limit=0", "limit=9999", "page=-1"] {
            let (status, _) = req(
                &app,
                Method::GET,
                &format!("{route}?{query}"),
                Some(&sa),
                None,
            )
            .await;
            assert_eq!(status, 400, "{route}?{query} -> {status}");
        }
        // Paramètres valides acceptés (liste complète, pagination non appliquée).
        let (status, _) = req(
            &app,
            Method::GET,
            &format!("{route}?page=2&limit=5"),
            Some(&sa),
            None,
        )
        .await;
        assert_eq!(status, 200, "{route}?page=2&limit=5 -> {status}");
    }
}

/// Issue #51 : une suppression bloquée par une clé étrangère (23503) renvoie
/// 409 Conflict « ressources liées » (et non 404 « Référence introuvable »).
#[actix_web::test]
async fn delete_club_bloque_par_fk_renvoie_409() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Un club existant.
    let club = common::sample_club(Uuid::new_v4());
    h.clubs.items.lock().unwrap().push(club.clone());

    // Simule une violation de FK (23503 mappée Conflict dans db.rs).
    *h.clubs.delete_error.lock().unwrap() = Some(DatabaseError::Conflict(
        "Opération impossible : des ressources liées existent (clé étrangère)".to_string(),
    ));

    let (status, body) = req(
        &app,
        Method::DELETE,
        &format!("/admin/clubs/{}", club.id),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("ressources liées"),
        "{body}"
    );
}

/// Issue #49 : POST /admin/championnats valide les règles métier —
/// total_journees > 0 et divisions non vide (400), organisateur existant
/// (404), unicité (league, season, name) (409).
#[actix_web::test]
async fn create_championship_valide_regles_metier() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);
    let organizer = h.super_admin.id;

    let champ = |tj: i64, divs: Vec<&str>, org: Uuid| {
        json!({
            "name": "Championnat D1 79",
            "season": "2026-2027",
            "league_id": common::sample_league_id(),
            "divisions": divs,
            "total_journees": tj,
            "classification_rules": {"primary": "points", "secondary": "diff", "tertiary": "points_for"},
            "organizer_id": org
        })
    };

    // total_journees négatif ou nul -> 400.
    for tj in [-5, 0] {
        let (status, _) = req(
            &app,
            Method::POST,
            "/admin/championnats",
            Some(&sa),
            Some(champ(tj, vec!["D1"], organizer)),
        )
        .await;
        assert_eq!(status, 400, "total_journees={tj}");
    }
    // divisions vide -> 400.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/championnats",
        Some(&sa),
        Some(champ(10, vec![], organizer)),
    )
    .await;
    assert_eq!(status, 400);
    // organisateur inexistant -> 404.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/championnats",
        Some(&sa),
        Some(champ(10, vec!["D1"], Uuid::nil())),
    )
    .await;
    assert_eq!(status, 404, "{body}");

    // Création valide -> 201.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/championnats",
        Some(&sa),
        Some(champ(10, vec!["D1"], organizer)),
    )
    .await;
    assert_eq!(status, 201);
    // Doublon (league, season, name) -> 409.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/championnats",
        Some(&sa),
        Some(champ(14, vec!["D1", "D2"], organizer)),
    )
    .await;
    assert_eq!(status, 409);
}

/// CRUD matchs : règles métier à la création (équipes distinctes, compétition
/// et équipes existantes), puis update des scores et suppression.
#[actix_web::test]
async fn crud_matchs_complet_avec_regles_metier() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);
    let organizer = h.super_admin.id;

    // Pré-requis : fédération (issue #44), club, 2 équipes, 1 compétition.
    let (_, fed_body) = req(
        &app,
        Method::POST,
        "/admin/federations",
        Some(&sa),
        Some(json!({"name": "CDSMR 79", "slug": "cdsmr-79"})),
    )
    .await;
    let fed_id = id_of(&fed_body);
    let (_, club_body) = req(
        &app,
        Method::POST,
        "/admin/clubs",
        Some(&sa),
        Some(json!({
            "name": "Club Match", "code": "CM", "city": "Niort",
            "league_id": common::sample_league_id(), "division_ids": [], "federation_id": fed_id
        })),
    )
    .await;
    let club_id = id_of(&club_body);
    let mut team_ids = Vec::new();
    for name in ["Equipe A", "Equipe B"] {
        let (_, body) = req(
            &app,
            Method::POST,
            "/admin/equipes",
            Some(&sa),
            Some(json!({"name": name, "club_id": club_id})),
        )
        .await;
        team_ids.push(id_of(&body));
    }
    let (_, comp_body) = req(
        &app,
        Method::POST,
        "/admin/competitions",
        Some(&sa),
        Some(json!({
            "name": "Coupe test", "competition_type": "cup", "category": "triplette",
            "material": "laiton", "season": "2026-2027", "format": "knockout",
            "registration_start": null, "registration_end": null,
            "start_date": null, "end_date": null,
            "is_public": true, "organizer_id": organizer
        })),
    )
    .await;
    let comp_id = id_of(&comp_body);

    let match_body = |t1: Uuid, t2: Uuid, comp: Uuid| {
        json!({
            "competition_id": comp,
            "competition_type": "cup",
            "team1_id": t1,
            "team2_id": t2,
            "date": "2026-12-01T10:00:00Z",
            "best_of": 13
        })
    };

    // team1 == team2 -> 400 (règle métier).
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/matchs",
        Some(&sa),
        Some(match_body(team_ids[0], team_ids[0], comp_id)),
    )
    .await;
    assert_eq!(status, 400);

    // Compétition inconnue -> 404 ; équipe inconnue -> 404.
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/matchs",
        Some(&sa),
        Some(match_body(team_ids[0], team_ids[1], Uuid::new_v4())),
    )
    .await;
    assert_eq!(status, 404);
    let (status, _) = req(
        &app,
        Method::POST,
        "/admin/matchs",
        Some(&sa),
        Some(match_body(Uuid::new_v4(), team_ids[1], comp_id)),
    )
    .await;
    assert_eq!(status, 404);

    // Création valide -> 201.
    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/matchs",
        Some(&sa),
        Some(match_body(team_ids[0], team_ids[1], comp_id)),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let match_id = id_of(&body);

    // Issue #48 : vainqueur incohérent avec le score -> 400.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        Some(json!({"team1_score": 3, "team2_score": 7, "winner": "team1"})),
    )
    .await;
    assert_eq!(status, 400, "{body}");

    // Issue #48 : completed sans la cible atteinte (13) -> 400.
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        Some(json!({"team1_score": 3, "team2_score": 7, "status": "completed"})),
    )
    .await;
    assert_eq!(status, 400);

    // Update des scores/statut -> 200.
    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        Some(
            json!({"team1_score": 13, "team2_score": 7, "status": "completed", "winner": "team1"}),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["team1_score"], 13);

    // Issue #48 : un match terminé ne peut pas revenir en arrière -> 400.
    let (status, _) = req(
        &app,
        Method::PUT,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        Some(json!({"status": "scheduled"})),
    )
    .await;
    assert_eq!(status, 400);

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/matchs/{match_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// CRUD actualités (l'auteur est le super admin connecté).
#[actix_web::test]
async fn crud_actualites_complet() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let sa = token_for(&h.super_admin);

    // Issue #50 : titre ou contenu vide -> 400 (et non un slug "" en 201).
    for body_json in [
        json!({"title": "", "content": ""}),
        json!({"title": "Titre", "content": "   "}),
    ] {
        let (status, body) = req(
            &app,
            Method::POST,
            "/admin/actualites",
            Some(&sa),
            Some(body_json),
        )
        .await;
        assert_eq!(status, 400, "{body}");
    }

    let (status, body) = req(
        &app,
        Method::POST,
        "/admin/actualites",
        Some(&sa),
        Some(json!({"title": "Grand tournoi de rentrée", "content": "Tout le contenu…", "published": true})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["data"]["slug"], "grand-tournoi-de-rentree");
    assert_eq!(body["data"]["author_id"], h.super_admin.id.to_string());
    let news_id = id_of(&body);

    let (status, body) = req(&app, Method::GET, "/admin/actualites", Some(&sa), None).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    let (status, body) = req(
        &app,
        Method::PUT,
        &format!("/admin/actualites/{news_id}"),
        Some(&sa),
        Some(json!({"title": "Tournoi de rentrée", "published": false})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"]["published"], false);

    let (status, _) = req(
        &app,
        Method::DELETE,
        &format!("/admin/actualites/{news_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = req(
        &app,
        Method::GET,
        &format!("/admin/actualites/{news_id}"),
        Some(&sa),
        None,
    )
    .await;
    assert_eq!(status, 404);
}

/// Issue #56 : sur les POST protégés, le contrôle de rôle (403) a lieu
/// AVANT la désérialisation du body (400) — l'extracteur d'auth est le
/// premier paramètre des handlers.
#[actix_web::test]
async fn ordre_extracteurs_403_avant_400_sur_post_proteges() {
    let h = harness();
    let app = admin_app(h.state.clone()).await;
    let fan = token_for(&h.fan);

    for (method, path) in [
        (Method::POST, "/admin/clubs"),
        (Method::POST, "/admin/joueurs"),
        (Method::POST, "/admin/equipes"),
        (Method::POST, "/admin/competitions"),
        (Method::POST, "/admin/championnats"),
        (Method::POST, "/admin/matchs"),
        (Method::POST, "/admin/actualites"),
        (Method::POST, "/admin/users"),
        (
            Method::PUT,
            "/admin/clubs/00000000-0000-0000-0000-000000000000",
        ),
    ] {
        let label = format!("{method} {path}");
        let (status, body) = req(&app, method, path, Some(&fan), Some(json!({}))).await;
        assert_eq!(status, 403, "{label} -> {status} : {body}");
    }
    // Sans token : 401 avant toute lecture du body.
    let (status, _) = req(&app, Method::POST, "/admin/clubs", None, Some(json!({}))).await;
    assert_eq!(status, 401);
}
