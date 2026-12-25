use super::*;
use palet_shared::{CompetitionType, MatchStatus};

fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

fn test_match() -> Match {
    let t = now();
    Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Tournament,
        journee: Some(3),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: Some(10),
        team2_score: Some(8),
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: None,
        current_scores: None,
        status: MatchStatus::InProgress,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: t,
        time: Some("14:00".to_string()),
        location: Some("Gymnase".to_string()),
        duration: Some("2h00".to_string()),
        created_at: t,
        updated_at: t,
        started_at: None,
        ended_at: None,
    }
}

fn test_sheet(m: &Match) -> MatchSheet {
    let t = now();
    MatchSheet {
        id: Uuid::new_v4(),
        match_id: m.id,
        championnat: Some("Championnat 79".to_string()),
        division: Some("D1".to_string()),
        date: m.date,
        journee: Some(5),
        heure_debut: Some("15:00".to_string()),
        heure_fin: Some("17:00".to_string()),
        temps_match: None,
        lieu: None,
        club_a_id: m.team1_id,
        club_b_id: m.team2_id,
        nom_responsable_a: Some("Alice".to_string()),
        nom_responsable_b: None,
        joueurs_a: vec![joueur(1, "Alice"), joueur(3, "Bob")],
        joueurs_b: vec![],
        score_a: Some(13),
        score_b: None,
        plaque: Some("P-42".to_string()),
        exempts_a: Some(2),
        exempts_b: None,
        remarques: Some("RAS".to_string()),
        signature_a: None,
        signature_b: None,
        created_at: t,
        updated_at: t,
    }
}

fn joueur(position: i32, nom: &str) -> MatchSheetPlayer {
    MatchSheetPlayer {
        position,
        player_id: None,
        nom_prenom: nom.to_string(),
        licence: None,
        jeune: false,
        points_marques: None,
        points_encaisses: None,
    }
}

// ---- normalize_players ----

#[test]
fn normalize_vide_donne_six_postes_vides() {
    let players = normalize_players(&[]);
    assert_eq!(players.len(), 6);
    for (i, p) in players.iter().enumerate() {
        assert_eq!(p.position, (i + 1) as i32);
        assert!(p.nom_prenom.is_empty());
        assert!(p.player_id.is_none());
    }
}

#[test]
fn normalize_place_les_joueurs_a_leur_position() {
    let players = normalize_players(&[joueur(2, "Bob"), joueur(5, "Chloé")]);
    assert_eq!(players.len(), 6);
    assert_eq!(players[1].nom_prenom, "Bob");
    assert_eq!(players[4].nom_prenom, "Chloé");
    assert!(players[0].nom_prenom.is_empty());
}

#[test]
fn normalize_ignore_les_positions_hors_limites() {
    let players = normalize_players(&[joueur(0, "Zero"), joueur(7, "Sept"), joueur(-1, "Moins")]);
    assert_eq!(players.len(), 6);
    assert!(players.iter().all(|p| p.nom_prenom.is_empty()));
}

#[test]
fn normalize_dernier_gagne_en_cas_de_doublon() {
    let players = normalize_players(&[joueur(1, "Premier"), joueur(1, "Second")]);
    assert_eq!(players[0].nom_prenom, "Second");
}

// ---- initial_form_values ----

#[test]
fn init_sans_feuille_replie_sur_le_match() {
    let m = test_match();
    let values = initial_form_values(&m, None);
    assert_eq!(values.journee, "3");
    assert_eq!(values.heure_debut, "14:00");
    assert_eq!(values.temps_match, "2h00");
    assert_eq!(values.lieu, "Gymnase");
    assert_eq!(values.score_a, "10");
    assert_eq!(values.score_b, "8");
    // Champs sans repli match : chaînes vides.
    assert!(values.championnat.is_empty());
    assert!(values.division.is_empty());
    assert!(values.heure_fin.is_empty());
    assert!(values.plaque.is_empty());
    assert!(values.exempts_a.is_empty());
    assert!(values.nom_resp_a.is_empty());
    assert!(values.remarques.is_empty());
    // Joueurs normalisés à 6 postes vides.
    assert_eq!(values.joueurs_a.len(), 6);
    assert_eq!(values.joueurs_b.len(), 6);
}

#[test]
fn init_avec_feuille_la_feuille_est_prioritaire() {
    let m = test_match();
    let sheet = test_sheet(&m);
    let values = initial_form_values(&m, Some(&sheet));
    assert_eq!(values.championnat, "Championnat 79");
    assert_eq!(values.division, "D1");
    assert_eq!(values.journee, "5"); // feuille (5) et non match (3)
    assert_eq!(values.heure_debut, "15:00"); // feuille et non match (14:00)
    assert_eq!(values.heure_fin, "17:00");
    assert_eq!(values.score_a, "13"); // feuille et non match (10)
    assert_eq!(values.plaque, "P-42");
    assert_eq!(values.exempts_a, "2");
    assert_eq!(values.nom_resp_a, "Alice");
    assert_eq!(values.remarques, "RAS");
}

#[test]
fn init_champs_feuille_absents_replis_et_absences() {
    let m = test_match();
    let mut sheet = test_sheet(&m);
    // Champs avec repli match : None dans la feuille → valeur du match.
    sheet.journee = None;
    sheet.heure_debut = None;
    sheet.temps_match = None;
    sheet.lieu = None;
    sheet.score_a = None;
    sheet.score_b = None;
    // Champs SANS repli match : None dans la feuille → chaîne vide.
    sheet.heure_fin = None;
    sheet.plaque = None;
    sheet.exempts_a = None;
    sheet.nom_responsable_a = None;
    sheet.remarques = None;

    let values = initial_form_values(&m, Some(&sheet));
    assert_eq!(values.journee, "3"); // repli match
    assert_eq!(values.heure_debut, "14:00"); // repli match (time)
    assert_eq!(values.temps_match, "2h00"); // repli match (duration)
    assert_eq!(values.lieu, "Gymnase"); // repli match (location)
    assert_eq!(values.score_a, "10"); // repli match
    assert_eq!(values.score_b, "8"); // repli match
    assert!(values.heure_fin.is_empty()); // pas de repli sur time
    assert!(values.plaque.is_empty());
    assert!(values.exempts_a.is_empty());
    assert!(values.nom_resp_a.is_empty());
    assert!(values.remarques.is_empty());
}

#[test]
fn init_joueurs_normalises_a_six_postes() {
    let m = test_match();
    let sheet = test_sheet(&m);
    let values = initial_form_values(&m, Some(&sheet));
    assert_eq!(values.joueurs_a.len(), 6);
    assert_eq!(values.joueurs_a[0].nom_prenom, "Alice");
    assert_eq!(values.joueurs_a[2].nom_prenom, "Bob");
    assert!(values.joueurs_a[1].nom_prenom.is_empty());
    assert_eq!(values.joueurs_b.len(), 6);
}

// ---- build_upsert_request ----

#[test]
fn requete_formulaire_vide_donne_des_none() {
    let m = test_match();
    let club_a = Uuid::new_v4();
    let club_b = Uuid::new_v4();
    let req = build_upsert_request(&SheetFormValues::default(), m.date, club_a, club_b);
    assert!(req.championnat.is_none());
    assert!(req.division.is_none());
    assert!(req.journee.is_none());
    assert!(req.heure_debut.is_none());
    assert!(req.score_a.is_none());
    assert!(req.score_b.is_none());
    assert!(req.plaque.is_none());
    assert!(req.exempts_a.is_none());
    assert!(req.remarques.is_none());
    assert!(req.signature_a.is_none());
    assert!(req.signature_b.is_none());
    assert_eq!(req.date, m.date);
    assert_eq!(req.club_a_id, club_a);
    assert_eq!(req.club_b_id, club_b);
    assert!(req.joueurs_a.is_empty());
    assert!(req.joueurs_b.is_empty());
}

#[test]
fn requete_valeurs_remplies_sont_transmises_et_trimees() {
    let m = test_match();
    let form = SheetFormValues {
        championnat: "  Championnat 79  ".to_string(),
        journee: "5".to_string(),
        score_a: "13".to_string(),
        exempts_a: "2".to_string(),
        plaque: "P-42".to_string(),
        remarques: "RAS".to_string(),
        joueurs_a: normalize_players(&[joueur(1, "Alice")]),
        ..SheetFormValues::default()
    };
    let req = build_upsert_request(&form, m.date, m.team1_id, m.team2_id);
    assert_eq!(req.championnat.as_deref(), Some("Championnat 79")); // trimé
    assert_eq!(req.journee, Some(5));
    assert_eq!(req.score_a, Some(13));
    assert_eq!(req.exempts_a, Some(2));
    assert_eq!(req.plaque.as_deref(), Some("P-42"));
    assert_eq!(req.remarques.as_deref(), Some("RAS"));
    assert_eq!(req.joueurs_a.len(), 6);
    assert_eq!(req.joueurs_a[0].nom_prenom, "Alice");
}

#[test]
fn requete_nombres_invalides_donnent_none_sans_trim() {
    let m = test_match();
    let form = SheetFormValues {
        journee: "abc".to_string(),
        score_a: "1.5".to_string(),
        score_b: " 3".to_string(), // espace : parse::<i32> échoue (pas de trim)
        exempts_a: String::new(),
        ..SheetFormValues::default()
    };
    let req = build_upsert_request(&form, m.date, m.team1_id, m.team2_id);
    assert!(req.journee.is_none());
    assert!(req.score_a.is_none());
    assert!(req.score_b.is_none());
    assert!(req.exempts_a.is_none());
}

#[test]
fn requete_texte_compose_d_espaces_donne_none() {
    let m = test_match();
    let form = SheetFormValues {
        championnat: "   ".to_string(),
        lieu: "\t".to_string(),
        ..SheetFormValues::default()
    };
    let req = build_upsert_request(&form, m.date, m.team1_id, m.team2_id);
    assert!(req.championnat.is_none());
    assert!(req.lieu.is_none());
}
