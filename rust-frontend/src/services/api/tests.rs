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
    let body = r#"{"data":null,"message":"Un compte existe déjà pour cet email","success":false}"#;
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
                    "league_id": "11111111-1111-1111-1111-111111111111",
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

    let parsed: ApiResponse<PaginatedResponse<Club>> = serde_json::from_str(body).expect("decode");
    assert_eq!(parsed.data.data.len(), 1);
    assert_eq!(parsed.data.data[0].city, "La Roche-sur-Yon");
}

/// Sample shaped exactly like `GET /divisions?league_id=<uuid>`.
#[test]
fn parses_division_list_response() {
    let body = r#"{
        "data": [
            {
                "id": "185420b2-3a6a-4d2a-acea-53f98733eee6",
                "name": "D1",
                "league_id": "11111111-1111-1111-1111-111111111111",
                "season": "2026-2027",
                "position": 1,
                "created_at": "2026-11-08T14:14:57.919667Z",
                "updated_at": "2026-11-08T14:14:57.919667Z"
            },
            {
                "id": "ff889101-9233-4f52-a032-ba486da2d62e",
                "name": "D2",
                "league_id": "11111111-1111-1111-1111-111111111111",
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
    assert_eq!(
        parsed.data[0].league_id,
        uuid::Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("uuid")
    );
}

#[test]
fn url_encode_percent_encodes_non_ascii() {
    assert_eq!(url_encode("Deux-Sèvres"), "Deux-S%C3%A8vres");
    assert_eq!(url_encode("D1"), "D1");
}

#[test]
fn query_string_omet_les_valeurs_absentes() {
    assert_eq!(query_string(&[]), "");
    assert_eq!(query_string(&[("a", None), ("b", None)]), "");
}

#[test]
fn query_string_joint_les_paires_dans_l_ordre_en_sautant_les_none() {
    assert_eq!(
        query_string(&[
            ("limit", Some("100".to_string())),
            ("q", Some("palet".to_string())),
            ("club_id", None),
            ("category", Some("D1".to_string())),
        ]),
        "limit=100&q=palet&category=D1"
    );
    // Sans aucun paramètre : chaîne vide (l'appelant garde son « ? »).
    assert_eq!(
        query_string(&[("q", None), ("club_id", None), ("category", None)]),
        ""
    );
}

#[test]
fn query_string_n_encode_rien() {
    // L'encodage reste à la charge de l'appelant (url_encode).
    assert_eq!(
        query_string(&[("q", Some("Deux-Sèvres".to_string()))]),
        "q=Deux-Sèvres"
    );
}
