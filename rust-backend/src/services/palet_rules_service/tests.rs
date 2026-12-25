use super::*;
use palet_shared::MancheScore;

#[test]
fn test_get_match_points_target_normal() {
    // GIVEN: A normal match (not final)
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting points target
    let target = service.get_match_points_target(CompetitionType::Championship, None);

    // THEN: Should be 13
    assert_eq!(target, 13);
}

#[test]
fn test_get_match_points_target_final() {
    // GIVEN: A final match
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting points target for final
    let target =
        service.get_match_points_target(CompetitionType::Tournament, Some("Finale".to_string()));

    // THEN: Should be 15
    assert_eq!(target, 15);
}

#[test]
fn test_get_match_points_target_la_balle() {
    // GIVEN: A match in "la balle" phase (final)
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting points target for "la balle"
    let target =
        service.get_match_points_target(CompetitionType::Tournament, Some("La Balle".to_string()));

    // THEN: Should be 15
    assert_eq!(target, 15);
}

#[test]
fn test_validate_manche_score_valid() {
    // GIVEN: Valid manche scores
    let service = PaletRulesServiceImpl::new();

    // WHEN: Validating scores
    let result = service.validate_manche_score(3, 1, 1);

    // THEN: Should succeed
    assert!(result.is_ok());
}

#[test]
fn test_validate_manche_score_negative() {
    // GIVEN: Negative score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Validating negative score
    let result = service.validate_manche_score(-1, 3, 1);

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
    let service = PaletRulesServiceImpl::new();

    // WHEN: Validating too high score
    let result = service.validate_manche_score(7, 0, 1);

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
    let service = PaletRulesServiceImpl::new();

    // WHEN: Validating total score too high
    let result = service.validate_manche_score(4, 3, 1);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::InvalidScore(msg)) = result {
        assert!(msg.contains("Total score per manche cannot exceed 6"));
    } else {
        panic!("Expected InvalidScore error");
    }
}

#[test]
fn test_calculate_manche_winner_team1() {
    // GIVEN: Team1 has higher score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Calculating winner
    let winner = service.calculate_manche_winner(3, 1);

    // THEN: Team1 should win
    assert_eq!(winner, Some(MatchWinner::Team1));
}

#[test]
fn test_calculate_manche_winner_team2() {
    // GIVEN: Team2 has higher score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Calculating winner
    let winner = service.calculate_manche_winner(1, 3);

    // THEN: Team2 should win
    assert_eq!(winner, Some(MatchWinner::Team2));
}

#[test]
fn test_calculate_manche_winner_draw() {
    // GIVEN: Both teams have same score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Calculating winner
    let winner = service.calculate_manche_winner(3, 3);

    // THEN: Should be None (draw)
    assert_eq!(winner, None);
}

#[test]
fn test_is_match_completed_13_points() {
    // GIVEN: Team1 reached 13 points
    let service = PaletRulesServiceImpl::new();

    // WHEN: Checking completion
    let completed = service.is_match_completed(13, 8, 13);

    // THEN: Should be completed
    assert!(completed);
}

#[test]
fn test_is_match_completed_15_points() {
    // GIVEN: Team2 reached 15 points in final
    let service = PaletRulesServiceImpl::new();

    // WHEN: Checking completion
    let completed = service.is_match_completed(12, 15, 15);

    // THEN: Should be completed
    assert!(completed);
}

#[test]
fn test_is_match_completed_not_yet() {
    // GIVEN: Neither team reached target
    let service = PaletRulesServiceImpl::new();

    // WHEN: Checking completion
    let completed = service.is_match_completed(10, 8, 13);

    // THEN: Should not be completed
    assert!(!completed);
}

#[test]
fn test_determine_match_winner_team1() {
    // GIVEN: Team1 has higher score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Determining winner
    let winner = service.determine_match_winner(13, 8);

    // THEN: Team1 should win
    assert_eq!(winner, Some(MatchWinner::Team1));
}

#[test]
fn test_determine_match_winner_team2() {
    // GIVEN: Team2 has higher score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Determining winner
    let winner = service.determine_match_winner(8, 13);

    // THEN: Team2 should win
    assert_eq!(winner, Some(MatchWinner::Team2));
}

#[test]
fn test_determine_match_winner_draw() {
    // GIVEN: Both teams have same score
    let service = PaletRulesServiceImpl::new();

    // WHEN: Determining winner
    let winner = service.determine_match_winner(13, 13);

    // THEN: Should be None (draw)
    assert_eq!(winner, None);
}

#[test]
fn test_get_championship_classification_rules() {
    // GIVEN: Palet rules service
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting classification rules
    let rules = service.get_championship_classification_rules();

    // THEN: Should have correct Palet Vendéen rules
    assert_eq!(rules.primary, palet_shared::ClassificationPrimary::Points);
    assert_eq!(rules.secondary, palet_shared::ClassificationSecondary::Diff);
    assert_eq!(
        rules.tertiary,
        palet_shared::ClassificationTertiary::PointsFor
    );
}

#[test]
fn test_calculate_team_classification_by_points() {
    // GIVEN: Teams with different points
    let service = PaletRulesServiceImpl::new();

    let team1 = palet_shared::ChampionshipTeam {
        position: 0,
        team_id: Uuid::new_v4(),
        stats: palet_shared::TeamStats {
            matches: 5,
            wins: 4,
            draws: 1,
            losses: 0,
            points_for: 45,
            points_against: 20,
            diff: 25,
            points: 13, // 4 wins * 3 + 1 draw * 1 = 13
            win_rate: 0.8,
        },
        form: vec![],
        status: palet_shared::TeamClassificationStatus::Qualified,
    };

    let team2 = palet_shared::ChampionshipTeam {
        position: 0,
        team_id: Uuid::new_v4(),
        stats: palet_shared::TeamStats {
            matches: 5,
            wins: 3,
            draws: 1,
            losses: 1,
            points_for: 40,
            points_against: 25,
            diff: 15,
            points: 10, // 3 wins * 3 + 1 draw * 1 = 10
            win_rate: 0.6,
        },
        form: vec![],
        status: palet_shared::TeamClassificationStatus::Qualified,
    };

    let team3 = palet_shared::ChampionshipTeam {
        position: 0,
        team_id: Uuid::new_v4(),
        stats: palet_shared::TeamStats {
            matches: 5,
            wins: 2,
            draws: 2,
            losses: 1,
            points_for: 35,
            points_against: 30,
            diff: 5,
            points: 8, // 2 wins * 3 + 2 draws * 1 = 8
            win_rate: 0.4,
        },
        form: vec![],
        status: palet_shared::TeamClassificationStatus::Safe,
    };

    let teams = vec![team1, team2, team3];

    // WHEN: Calculating classification
    let classified_teams = service.calculate_team_classification(teams);

    // THEN: Teams should be sorted by points
    assert_eq!(classified_teams.len(), 3);
    assert_eq!(classified_teams[0].stats.points, 13);
    assert_eq!(classified_teams[1].stats.points, 10);
    assert_eq!(classified_teams[2].stats.points, 8);
    assert_eq!(classified_teams[0].position, 1);
    assert_eq!(classified_teams[1].position, 2);
    assert_eq!(classified_teams[2].position, 3);
}

#[test]
fn test_calculate_team_classification_by_diff() {
    // GIVEN: Teams with same points but different diffs
    let service = PaletRulesServiceImpl::new();

    let team1 = palet_shared::ChampionshipTeam {
        position: 0,
        team_id: Uuid::new_v4(),
        stats: palet_shared::TeamStats {
            matches: 5,
            wins: 3,
            draws: 1,
            losses: 1,
            points_for: 50,
            points_against: 20,
            diff: 30,
            points: 10,
            win_rate: 0.6,
        },
        form: vec![],
        status: palet_shared::TeamClassificationStatus::Qualified,
    };

    let team2 = palet_shared::ChampionshipTeam {
        position: 0,
        team_id: Uuid::new_v4(),
        stats: palet_shared::TeamStats {
            matches: 5,
            wins: 3,
            draws: 1,
            losses: 1,
            points_for: 45,
            points_against: 25,
            diff: 20,
            points: 10,
            win_rate: 0.6,
        },
        form: vec![],
        status: palet_shared::TeamClassificationStatus::Qualified,
    };

    let teams = vec![team1, team2];

    // WHEN: Calculating classification
    let classified_teams = service.calculate_team_classification(teams);

    // THEN: Teams should be sorted by diff (secondary rule)
    assert_eq!(classified_teams.len(), 2);
    assert_eq!(classified_teams[0].stats.diff, 30);
    assert_eq!(classified_teams[1].stats.diff, 20);
}

#[test]
fn test_get_win_points() {
    // GIVEN: Palet rules service
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting win points
    let points = service.get_win_points();

    // THEN: Should be 3
    assert_eq!(points, 3);
}

#[test]
fn test_get_draw_points() {
    // GIVEN: Palet rules service
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting draw points
    let points = service.get_draw_points();

    // THEN: Should be 1
    assert_eq!(points, 1);
}

#[test]
fn test_get_loss_points() {
    // GIVEN: Palet rules service
    let service = PaletRulesServiceImpl::new();

    // WHEN: Getting loss points
    let points = service.get_loss_points();

    // THEN: Should be 0
    assert_eq!(points, 0);
}

#[test]
fn test_validate_championship_rules_valid() {
    // GIVEN: A championship with valid Palet Vendéen rules
    let service = PaletRulesServiceImpl::new();

    let championship = palet_shared::Championship {
        id: Uuid::new_v4(),
        name: "Test Championship".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: palet_shared::ClassificationPrimary::Points,
            secondary: palet_shared::ClassificationSecondary::Diff,
            tertiary: palet_shared::ClassificationTertiary::PointsFor,
        },
        status: palet_shared::CompetitionStatus::Pending,
        current_journee: None,
        current_phase: None,
        organizer_id: Uuid::new_v4(),
        created_at: time::OffsetDateTime::now_utc(),
        updated_at: time::OffsetDateTime::now_utc(),
    };

    // WHEN: Validating rules
    let result = service.validate_championship_rules(&championship);

    // THEN: Should succeed
    assert!(result.is_ok());
}

#[test]
fn test_validate_championship_rules_invalid_primary() {
    // GIVEN: A championship with invalid primary rule
    let service = PaletRulesServiceImpl::new();

    let championship = palet_shared::Championship {
        id: Uuid::new_v4(),
        name: "Test Championship".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: palet_shared::ClassificationPrimary::WinRate, // Invalid for Palet
            secondary: palet_shared::ClassificationSecondary::Diff,
            tertiary: palet_shared::ClassificationTertiary::PointsFor,
        },
        status: palet_shared::CompetitionStatus::Pending,
        current_journee: None,
        current_phase: None,
        organizer_id: Uuid::new_v4(),
        created_at: time::OffsetDateTime::now_utc(),
        updated_at: time::OffsetDateTime::now_utc(),
    };

    // WHEN: Validating rules
    let result = service.validate_championship_rules(&championship);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::RuleViolation(msg)) = result {
        assert!(msg.contains("Invalid primary classification rule"));
    } else {
        panic!("Expected RuleViolation error");
    }
}

#[test]
fn test_validate_match_rules_valid() {
    // GIVEN: A match with valid Palet Vendéen rules
    let service = PaletRulesServiceImpl::new();

    let match_obj = palet_shared::Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: Some(13),
        team2_score: Some(8),
        winner: Some(MatchWinner::Team1),
        manches: Some(vec![
            MancheScore {
                number: 1,
                team1: 3,
                team2: 1,
                winner: Some(MatchWinner::Team1),
            },
            MancheScore {
                number: 2,
                team1: 4,
                team2: 2,
                winner: Some(MatchWinner::Team1),
            },
        ]),
        best_of: Some(13),
        current_manche: Some(2),
        current_scores: None,
        status: MatchStatus::Completed,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: time::OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: time::OffsetDateTime::now_utc(),
        updated_at: time::OffsetDateTime::now_utc(),
        started_at: Some(time::OffsetDateTime::now_utc()),
        ended_at: Some(time::OffsetDateTime::now_utc()),
    };

    // WHEN: Validating rules
    let result = service.validate_match_rules(&match_obj);

    // THEN: Should succeed
    assert!(result.is_ok());
}

#[test]
fn test_validate_match_rules_invalid_best_of() {
    // GIVEN: A match with invalid best_of value
    let service = PaletRulesServiceImpl::new();

    let match_obj = palet_shared::Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: Some(13),
        team2_score: Some(8),
        winner: Some(MatchWinner::Team1),
        manches: None,
        best_of: Some(10), // Invalid: must be 13 or 15
        current_manche: None,
        current_scores: None,
        status: MatchStatus::Completed,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: time::OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: time::OffsetDateTime::now_utc(),
        updated_at: time::OffsetDateTime::now_utc(),
        started_at: Some(time::OffsetDateTime::now_utc()),
        ended_at: Some(time::OffsetDateTime::now_utc()),
    };

    // WHEN: Validating rules
    let result = service.validate_match_rules(&match_obj);

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(PaletRulesError::RuleViolation(msg)) = result {
        assert!(msg.contains("Invalid best_of value"));
    } else {
        panic!("Expected RuleViolation error");
    }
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
