use super::*;
use palet_shared::{DominantHand, LicenseStatus, PlayerStatus};
use time::OffsetDateTime;

fn test_player(id: Uuid, full_name: &str) -> Player {
    let t = OffsetDateTime::now_utc();
    Player {
        id,
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
        full_name: full_name.to_string(),
        alias: None,
        email: "jean@example.fr".to_string(),
        photo: None,
        status: PlayerStatus::Active,
        birth_date: t,
        age: 30,
        birth_place: None,
        nationality: "Française".to_string(),
        dominant_hand: DominantHand::Right,
        play_style: None,
        phone: None,
        address: None,
        city: None,
        postal_code: None,
        club_id: Uuid::new_v4(),
        club_number: None,
        category: "senior".to_string(),
        license_number: "L-123".to_string(),
        license_date: t,
        license_status: LicenseStatus::Valid,
        registration_date: t,
        created_at: t,
        updated_at: t,
    }
}

// ---- MatchAction::success_message ----

#[test]
fn message_start() {
    assert_eq!(
        MatchAction::Start(Uuid::new_v4()).success_message(),
        "Match démarré"
    );
}

#[test]
fn message_manche_inclut_les_scores() {
    assert_eq!(
        MatchAction::Manche(Uuid::new_v4(), 11, 7, 2).success_message(),
        "Manche enregistrée : 11 - 7"
    );
}

#[test]
fn message_complete() {
    assert_eq!(
        MatchAction::Complete(Uuid::new_v4(), "team1".to_string()).success_message(),
        "Match terminé"
    );
}

#[test]
fn message_verify() {
    assert_eq!(
        MatchAction::Verify(Uuid::new_v4()).success_message(),
        "Résultat vérifié"
    );
}

#[test]
fn message_unverify() {
    assert_eq!(
        MatchAction::Unverify(Uuid::new_v4()).success_message(),
        "Vérification annulée"
    );
}

// ---- score_line ----

#[test]
fn score_line_avec_les_deux_scores() {
    assert_eq!(score_line(Some(3), Some(1)), "3 - 1");
}

#[test]
fn score_line_sans_les_deux_scores_donne_tiret() {
    assert_eq!(score_line(None, Some(1)), "—");
    assert_eq!(score_line(Some(3), None), "—");
    assert_eq!(score_line(None, None), "—");
}

// ---- parse_manche_scores ----

#[test]
fn parse_manche_valide() {
    assert_eq!(parse_manche_scores("11", "7"), Some((11, 7)));
}

#[test]
fn parse_manche_invalide_ou_vide() {
    assert_eq!(parse_manche_scores("abc", "7"), None);
    assert_eq!(parse_manche_scores("11", ""), None);
    assert_eq!(parse_manche_scores("", ""), None);
}

#[test]
fn parse_manche_sans_trim_comportement_historique() {
    // « 3 » avec espace est refusé : le parse historique ne trimaint pas.
    assert_eq!(parse_manche_scores(" 3", "7"), None);
    assert_eq!(parse_manche_scores("3", "7 "), None);
}

// ---- player_display_name ----

#[test]
fn nom_complet_quand_le_joueur_est_trouve() {
    let id = Uuid::new_v4();
    let players = vec![test_player(id, "Jean Dupont")];
    assert_eq!(player_display_name(&players, &id), "Jean Dupont");
}

#[test]
fn prefixe_uuid_quand_le_joueur_est_absent() {
    let id = Uuid::new_v4();
    let players = vec![test_player(Uuid::new_v4(), "Autre Joueur")];
    let attendu: String = id.to_string().chars().take(8).collect();
    assert_eq!(player_display_name(&players, &id), attendu);
    assert_eq!(attendu.len(), 8);
}
