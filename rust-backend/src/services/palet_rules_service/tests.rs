use super::*;
use palet_shared::CompetitionType;

// ------------------------------------------------------------------
// Règles de score Palet Vendéen (fonctions pures utilisées en production
// par validate_manche / validate_complete / validate_update /
// match_points_target)
// ------------------------------------------------------------------

#[test]
fn test_get_match_points_target_normal() {
    // GIVEN: A normal match (not final)
    // WHEN: Getting points target
    let target = phase_points_target(None);

    // THEN: Should be 13
    assert_eq!(target, 13);
}

#[test]
fn test_get_match_points_target_final() {
    // GIVEN: A final match
    // WHEN: Getting points target for final
    let target = phase_points_target(Some("Finale"));

    // THEN: Should be 15
    assert_eq!(target, 15);
}

#[test]
fn test_get_match_points_target_la_balle() {
    // GIVEN: A match in "la balle" phase (final)
    // WHEN: Getting points target for "la balle"
    let target = phase_points_target(Some("La Balle"));

    // THEN: Should be 15
    assert_eq!(target, 15);
}

#[test]
fn test_validate_manche_score_valid() {
    // GIVEN: Valid manche scores
    // WHEN: Validating scores
    let result = validate_manche_score(3, 1);

    // THEN: Should succeed
    assert!(result.is_ok());
}

#[test]
fn test_validate_manche_score_negative() {
    // GIVEN: Negative score
    // WHEN: Validating negative score
    let result = validate_manche_score(-1, 3);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::InvalidScore(msg)) = result {
        assert!(msg.contains("negative"));
    } else {
        panic!("Expected InvalidScore error");
    }
}

#[test]
fn test_validate_manche_score_too_high() {
    // GIVEN: Score exceeding maximum (6)
    // WHEN: Validating too high score
    let result = validate_manche_score(7, 0);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::InvalidScore(msg)) = result {
        assert!(msg.contains("cannot exceed 6"));
    } else {
        panic!("Expected InvalidScore error");
    }
}

#[test]
fn test_validate_manche_score_total_too_high() {
    // GIVEN: Total score exceeding maximum (6)
    // WHEN: Validating total score too high
    let result = validate_manche_score(4, 3);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::InvalidScore(msg)) = result {
        assert!(msg.contains("Total score per manche cannot exceed 6"));
    } else {
        panic!("Expected InvalidScore error");
    }
}

#[test]
fn test_is_match_completed_13_points() {
    // GIVEN: Team1 reached 13 points
    // WHEN: Checking completion
    let completed = is_match_completed(13, 8, 13);

    // THEN: Should be completed
    assert!(completed);
}

#[test]
fn test_is_match_completed_15_points() {
    // GIVEN: Team2 reached 15 points in final
    // WHEN: Checking completion
    let completed = is_match_completed(12, 15, 15);

    // THEN: Should be completed
    assert!(completed);
}

#[test]
fn test_is_match_completed_not_yet() {
    // GIVEN: Neither team reached target
    // WHEN: Checking completion
    let completed = is_match_completed(10, 8, 13);

    // THEN: Should not be completed
    assert!(!completed);
}

#[test]
fn test_determine_match_winner_team1() {
    // GIVEN: Team1 has higher score
    // WHEN: Determining winner
    let winner = determine_match_winner(13, 8);

    // THEN: Team1 should win
    assert_eq!(winner, Some(MatchWinner::Team1));
}

#[test]
fn test_determine_match_winner_team2() {
    // GIVEN: Team2 has higher score
    // WHEN: Determining winner
    let winner = determine_match_winner(8, 13);

    // THEN: Team2 should win
    assert_eq!(winner, Some(MatchWinner::Team2));
}

#[test]
fn test_determine_match_winner_draw() {
    // GIVEN: Both teams have same score
    // WHEN: Determining winner
    let winner = determine_match_winner(13, 13);

    // THEN: Should be None (draw)
    assert_eq!(winner, None);
}

// ------------------------------------------------------------------
// Issue #35 : validation du cycle de vie des matchs (fonctions pures)
// ------------------------------------------------------------------

fn fixture_match(status: MatchStatus, verified: bool) -> Match {
    let now = time::OffsetDateTime::now_utc();
    Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Tournament,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: None,
        team2_score: None,
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: Some(0),
        current_scores: Some(palet_shared::CurrentScores {
            team1: 0,
            team2: 0,
            manche: 0,
        }),
        status,
        verified,
        verified_by: None,
        verified_at: None,
        date: now,
        time: None,
        location: None,
        duration: None,
        created_at: now,
        updated_at: now,
        started_at: None,
        ended_at: None,
    }
}

#[test]
fn validate_create_match_refuse_equipe_contre_soi_meme_issue35() {
    let t = Uuid::new_v4();
    let res = validate_create_match(t, t, Some(13));
    assert!(res.is_err(), "team1 == team2 doit être refusé");
    assert!(validate_create_match(t, Uuid::new_v4(), Some(13)).is_ok());
}

#[test]
fn validate_create_match_refuse_best_of_invalide_issue35() {
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    assert!(validate_create_match(a, b, None).is_ok());
    assert!(validate_create_match(a, b, Some(13)).is_ok());
    assert!(validate_create_match(a, b, Some(15)).is_ok());
    assert!(
        validate_create_match(a, b, Some(7)).is_err(),
        "best_of=7 doit être refusé"
    );
}

#[test]
fn validate_manche_refuse_hors_match_en_cours_issue35() {
    let m = fixture_match(MatchStatus::Scheduled, false);
    assert!(
        validate_manche(&m, 3, 2, 1).is_err(),
        "manche sur match programmé"
    );
    let m = fixture_match(MatchStatus::Completed, false);
    assert!(
        validate_manche(&m, 3, 2, 1).is_err(),
        "manche sur match terminé"
    );
}

#[test]
fn validate_manche_refuse_scores_invalides_issue35() {
    let mut m = fixture_match(MatchStatus::InProgress, false);
    assert!(validate_manche(&m, -1, 2, 1).is_err(), "score négatif");
    assert!(
        validate_manche(&m, 7, 0, 1).is_err(),
        "score > 6 par manche"
    );
    m.current_manche = Some(3);
    assert!(
        validate_manche(&m, 3, 2, 1).is_err(),
        "numéro de manche désynchronisé (attendu 4)"
    );
    assert!(validate_manche(&m, 3, 2, 4).is_ok());
}

#[test]
fn validate_manche_refuse_si_cible_deja_atteinte_issue35() {
    let mut m = fixture_match(MatchStatus::InProgress, false);
    m.current_scores = Some(palet_shared::CurrentScores {
        team1: 13,
        team2: 4,
        manche: 3,
    });
    m.current_manche = Some(3);
    assert!(
        validate_manche(&m, 2, 1, 4).is_err(),
        "ne peut plus ajouter de manche à 13-4"
    );
}

#[test]
fn validate_complete_exige_cible_atteinte_et_vainqueur_coherent_issue35() {
    let mut m = fixture_match(MatchStatus::InProgress, false);
    m.current_scores = Some(palet_shared::CurrentScores {
        team1: 10,
        team2: 8,
        manche: 2,
    });
    m.team1_score = Some(10);
    m.team2_score = Some(8);
    // cible non atteinte -> refus
    assert!(validate_complete(&m, MatchWinner::Team1).is_err());
    // 13-8 : team1 gagne
    m.current_scores = Some(palet_shared::CurrentScores {
        team1: 13,
        team2: 8,
        manche: 3,
    });
    m.team1_score = Some(13);
    m.team2_score = Some(8);
    assert!(validate_complete(&m, MatchWinner::Team1).is_ok());
    assert!(
        validate_complete(&m, MatchWinner::Team2).is_err(),
        "vainqueur incohérent avec 13-8"
    );
    // hors match en cours -> refus
    let m2 = fixture_match(MatchStatus::Scheduled, false);
    assert!(validate_complete(&m2, MatchWinner::Team1).is_err());
}

#[test]
fn validate_update_interdit_match_verifie_et_retour_arriere_issue35() {
    let m = fixture_match(MatchStatus::Completed, true);
    let req = palet_shared::UpdateMatchRequest {
        team1_score: None,
        team2_score: None,
        status: Some(MatchStatus::Scheduled),
        winner: None,
        verified: None,
    };
    assert!(
        validate_update(&m, &req).is_err(),
        "match vérifié immutable"
    );

    let m = fixture_match(MatchStatus::Completed, false);
    assert!(
        validate_update(&m, &req).is_err(),
        "pas de retour arrière depuis completed"
    );
    let req_ok = palet_shared::UpdateMatchRequest {
        team1_score: Some(13),
        team2_score: None,
        status: None,
        winner: Some(MatchWinner::Team1),
        verified: None,
    };
    // completed 13-x : winner team1 cohérent -> ok (m.team2_score None -> 0? non, cohérence exige scores présents)
    let mut m = fixture_match(MatchStatus::Completed, false);
    m.team1_score = Some(13);
    m.team2_score = Some(8);
    assert!(validate_update(&m, &req_ok).is_ok());
    let req_bad_score = palet_shared::UpdateMatchRequest {
        team1_score: Some(-5),
        ..req_ok.clone()
    };
    assert!(
        validate_update(&m, &req_bad_score).is_err(),
        "score négatif refusé"
    );
}
