//! Tests serde des DTOs : champs optionnels, round-trips JSON et distinction
//! absent / null / valeur.
//!
//! Déplacés depuis le module inline `#[cfg(test)]` de `src/lib.rs` : ils ne
//! testent que l'API publique de `palet_shared`.

use palet_shared::*;
use time::OffsetDateTime;
use uuid::Uuid;

/// Issue #47 : un champ `Option` avec `serde(with)` doit rester
/// optionnel dans le JSON (champ absent = None, pas un 400
/// « missing field »).
#[test]
fn champs_option_avec_serde_with_restent_optionnels() {
    // CreatePlayerRequest sans license_date -> None.
    let player: CreatePlayerRequest = serde_json::from_value(serde_json::json!({
        "first_name": "Jean",
        "last_name": "Test",
        "email": "jean.test@example.fr",
        "birth_date": "1990-05-05T00:00:00Z",
        "nationality": "FR",
        "dominant_hand": "right",
        "category": "senior",
        "club_id": Uuid::nil(),
        "license_number": null
    }))
    .expect("champ absent = None, pas d'erreur");
    assert!(player.license_date.is_none());

    // CreateCompetitionRequest sans les 4 dates -> None.
    let comp: CreateCompetitionRequest = serde_json::from_value(serde_json::json!({
        "name": "Coupe test",
        "code": null,
        "competition_type": "cup",
        "category": "triplette",
        "material": "fonte",
        "season": "2026-2027",
        "description": null,
        "location": null,
        "format": "knockout",
        "max_teams": 16,
        "fee": null,
        "is_public": true,
        "organizer_id": Uuid::nil()
    }))
    .expect("champs dates absents = None");
    assert!(comp.registration_start.is_none());
    assert!(comp.registration_end.is_none());
    assert!(comp.start_date.is_none());
    assert!(comp.end_date.is_none());

    // UpdateCompetitionRequest sans dates -> None ; avec null -> None aussi.
    let upd: UpdateCompetitionRequest = serde_json::from_value(serde_json::json!({
        "status": "registration"
    }))
    .expect("update partiel sans dates");
    assert!(upd.start_date.is_none());
    let upd_null: UpdateCompetitionRequest = serde_json::from_value(serde_json::json!({
        "start_date": null
    }))
    .expect("null explicite accepté");
    assert!(upd_null.start_date.is_none());
}

#[test]
fn division_json_round_trip() {
    let division = Division {
        id: Uuid::new_v4(),
        name: "D1".to_string(),
        league_id: Uuid::new_v4(),
        season: "2026-2027".to_string(),
        position: 1,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
    };

    let json = serde_json::to_string(&division).expect("serialize");
    let back: Division = serde_json::from_str(&json).expect("deserialize");

    assert_eq!(back, division);
    assert_eq!(back.name, "D1");
    assert_eq!(back.league_id, division.league_id);
}

#[test]
fn register_request_ignore_les_champs_club_id_et_license_forces() {
    // Issue #33 : un client ne peut pas choisir son club à l'inscription.
    // Les clés inconnues sont ignorées (pas d'erreur 400 pour rester
    // rétrocompatible), elles n'existent tout simplement plus sur le type.
    let json = serde_json::json!({
        "email": "jean@example.fr",
        "password": "motdepasse-solide",
        "first_name": "Jean",
        "last_name": "Dupont",
        "club_id": "e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb",
        "license_number": "79-99999"
    });
    let req: RegisterRequest = serde_json::from_value(json).expect("désérialisation");
    assert_eq!(req.email, "jean@example.fr");
}

#[test]
fn update_user_role_request_club_id_et_license_optionnels() {
    let minimal: UpdateUserRoleRequest =
        serde_json::from_str(r#"{"role":"club"}"#).expect("sans club_id");
    assert_eq!(minimal.club_id, None);
    assert_eq!(minimal.license_number, None);
    let complet: UpdateUserRoleRequest = serde_json::from_str(
        r#"{"role":"club","club_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb","license_number":"79-12345"}"#,
    )
    .expect("avec club_id");
    assert!(complet.club_id.is_some());
    assert_eq!(complet.license_number.as_deref(), Some("79-12345"));
}

#[test]
fn auth_response_json_round_trip() {
    let response = AuthResponse {
        token: AuthToken {
            access_token: "access".to_string(),
            refresh_token: "refresh".to_string(),
            expires_in: 86400,
            token_type: "Bearer".to_string(),
        },
        user: UserProfile {
            id: Uuid::new_v4(),
            email: "jean.dupont@example.fr".to_string(),
            username: None,
            first_name: "Jean".to_string(),
            last_name: "Dupont".to_string(),
            role: UserRole::Joueur,
            club_id: None,
            license_number: Some("85-12345".to_string()),
            category: "senior".to_string(),
            status: UserStatus::Active,
            email_verified: false,
            created_at: OffsetDateTime::now_utc(),
        },
    };
    let json = serde_json::to_string(&response).expect("serialize");
    let back: AuthResponse = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, response);
    assert_eq!(back.user.role, UserRole::Joueur);
}

#[test]
fn admin_update_user_request_distinguishes_absent_null_et_valeur_pour_club_id() {
    // absent -> None (inchangé)
    let req: AdminUpdateUserRequest = serde_json::from_str(r#"{"first_name":"Jean"}"#).unwrap();
    assert_eq!(req.club_id, None);
    // null -> Some(None) (effacé)
    let req: AdminUpdateUserRequest = serde_json::from_str(r#"{"club_id":null}"#).unwrap();
    assert_eq!(req.club_id, Some(None));
    // uuid -> Some(Some(id))
    let req: AdminUpdateUserRequest =
        serde_json::from_str(r#"{"club_id":"e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb"}"#).unwrap();
    assert_eq!(
        req.club_id,
        Some(Some(
            Uuid::parse_str("e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb").unwrap()
        ))
    );
}
