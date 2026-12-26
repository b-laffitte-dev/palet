use super::*;

fn team(id: &str, name: &str) -> Team {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "name": name,
        "club_id": "00000000-0000-0000-0000-000000000000",
        "captain_id": null,
        "logo": null,
        "stats": {
            "matches": 0, "wins": 0, "draws": 0, "losses": 0,
            "points_for": 0, "points_against": 0, "diff": 0, "points": 0, "win_rate": 0.0
        },
        "status": "active",
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    }))
    .expect("team de test valide")
}

fn club(id: &str, name: &str) -> Club {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "name": name,
        "nickname": null,
        "code": "TST",
        "logo": null,
        "address": null,
        "city": "Testville",
        "postal_code": null,
        "league_id": "11111111-1111-1111-1111-111111111111",
        "division": "D2",
        "status": "active",
        "players_count": 0,
        "teams_count": 0,
        "contact_email": null,
        "contact_phone": null,
        "website": null,
        "social": { "facebook": null, "twitter": null, "instagram": null },
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    }))
    .expect("club de test valide")
}

#[test]
fn team_name_trouve_le_nom_dans_les_equipes() {
    let teams = vec![team("11111111-1111-1111-1111-111111111111", "Airvault A")];
    let id = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    assert_eq!(team_name(&teams, &[], &id), "Airvault A");
}

#[test]
fn team_name_retombe_sur_le_club_quand_pas_d_equipe() {
    // Vague 1 : les matchs/classements référencent l'id du club.
    let clubs = vec![club(
        "38c14d11-aa95-4f48-aff9-c2a2422669e1",
        "Niort Palet Club",
    )];
    let id = Uuid::parse_str("38c14d11-aa95-4f48-aff9-c2a2422669e1").unwrap();
    assert_eq!(team_name(&[], &clubs, &id), "Niort Palet Club");
}

#[test]
fn team_name_equipe_gagne_sur_le_club() {
    let id = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    let teams = vec![team("11111111-1111-1111-1111-111111111111", "Airvault A")];
    let clubs = vec![club(
        "11111111-1111-1111-1111-111111111111",
        "Airvault Palet Club",
    )];
    assert_eq!(team_name(&teams, &clubs, &id), "Airvault A");
}

#[test]
fn team_name_inconnu_affiche_un_extrait_d_uuid() {
    let id = Uuid::parse_str("38c14d11-aa95-4f48-aff9-c2a2422669e1").unwrap();
    assert_eq!(team_name(&[], &[], &id), "38c14d11");
}
