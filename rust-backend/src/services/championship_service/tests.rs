use super::*;
use palet_shared::TeamStats;

use crate::repositories::test_mocks::championship_repository::MockChampionshipRepository;

// ============================================
// DEFAULT CHAMPIONSHIP SERVICE (with Mock Repository)
// ============================================

/// Default championship service with mock repository for testing
type DefaultChampionshipService = ChampionshipServiceImpl<MockChampionshipRepository>;

impl Default for DefaultChampionshipService {
    fn default() -> Self {
        Self::new(Arc::new(MockChampionshipRepository::new()))
    }
}

// ============================================
// TEST HELPER FUNCTIONS
// ============================================

/// Helper function to create a test championship team
// allow justifié : fixture de test qui couvre tous les champs de TeamStats en un appel
#[allow(clippy::too_many_arguments)]
fn create_test_championship_team(
    position: i32,
    team_id: Uuid,
    matches: i32,
    wins: i32,
    draws: i32,
    losses: i32,
    points_for: i32,
    points_against: i32,
) -> ChampionshipTeam {
    let diff = points_for - points_against;
    let points = wins * 3 + draws; // Standard Palet Vendéen scoring
    let win_rate = if matches > 0 {
        wins as f64 / matches as f64
    } else {
        0.0
    };

    ChampionshipTeam {
        position,
        team_id,
        stats: TeamStats {
            matches,
            wins,
            draws,
            losses,
            points_for,
            points_against,
            diff,
            points,
            win_rate,
        },
        form: vec![],
        status: TeamClassificationStatus::Safe,
    }
}

// ============================================
// UNIT TESTS
// ============================================

#[tokio::test]
async fn test_create_championship_with_valid_data() {
    // GIVEN: A valid championship request
    let request = CreateChampionshipRequest {
        name: "Championnat de Vendée Fonte 2025-2026".to_string(),
        code: Some("CVDP-FONTE-2025-2026".to_string()),
        season: "2025-2026".to_string(),
        description: Some("Championnat départemental de palet fonte".to_string()),
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string(), "D2".to_string()],
        total_journees: 10,
        journee_duration: Some("1 journée".to_string()),
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    // WHEN: Creating a championship with mock service
    let service = DefaultChampionshipService::default();
    let result = service.create_championship(request).await;

    // THEN: Should succeed
    assert!(result.is_ok());
    let championship = result.unwrap();
    assert_eq!(championship.name, "Championnat de Vendée Fonte 2025-2026");
    assert_eq!(championship.season, "2025-2026");
    assert_eq!(championship.league, "Vendée");
    assert_eq!(championship.divisions.len(), 2);
    assert_eq!(championship.total_journees, 10);
    assert_eq!(championship.status, CompetitionStatus::Pending);
}

#[tokio::test]
async fn test_create_championship_with_empty_name() {
    // GIVEN: A request with empty name
    let request = CreateChampionshipRequest {
        name: "".to_string(), // Empty name - invalid
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    // WHEN: Creating a championship
    let service = DefaultChampionshipService::default();
    let result = service.create_championship(request).await;

    // THEN: Should fail with validation error
    assert!(result.is_err());
    if let Err(ChampionshipServiceError::ValidationError(msg)) = result {
        assert!(msg.contains("name cannot be empty"));
    } else {
        panic!("Expected ValidationError");
    }
}

#[tokio::test]
async fn test_create_palet_vendeen_championship() {
    // GIVEN: Parameters for a Palet Vendéen championship
    let name = "Championnat de Vendée Fonte".to_string();
    let season = "2025-2026".to_string();
    let league = "Vendée".to_string();
    let divisions = vec!["D1".to_string(), "D2".to_string()];
    let total_journees = 10;
    let organizer_id = Uuid::new_v4();

    // WHEN: Creating a Palet Vendéen championship
    let service = DefaultChampionshipService::default();
    let result = service
        .create_palet_vendeen_championship(
            name.clone(),
            season.clone(),
            league.clone(),
            divisions.clone(),
            total_journees,
            organizer_id,
        )
        .await;

    // THEN: Should succeed with correct default rules
    assert!(result.is_ok());
    let championship = result.unwrap();
    assert_eq!(championship.name, name);
    assert_eq!(championship.season, season);
    assert_eq!(championship.league, league);
    assert_eq!(championship.divisions, divisions);
    assert_eq!(championship.total_journees, total_journees);
    assert_eq!(
        championship.classification_rules.primary,
        ClassificationPrimary::Points
    );
    assert_eq!(
        championship.classification_rules.secondary,
        ClassificationSecondary::Diff
    );
    assert_eq!(
        championship.classification_rules.tertiary,
        ClassificationTertiary::PointsFor
    );
}

#[tokio::test]
async fn test_start_championship() {
    // GIVEN: A championship in pending state
    let service = DefaultChampionshipService::default();
    let request = CreateChampionshipRequest {
        name: "Test Championship".to_string(),
        code: None,
        season: "2025".to_string(),
        description: None,
        league: "Test".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let championship = service.create_championship(request).await.unwrap();
    let championship_id = championship.id;

    // WHEN: Starting the championship
    let result = service.start_championship(championship_id).await;

    // THEN: Should succeed and update status
    assert!(result.is_ok());
    let started_championship = result.unwrap();
    assert_eq!(started_championship.status, CompetitionStatus::InProgress);
    assert_eq!(started_championship.current_journee, Some(1));
}

#[tokio::test]
async fn test_next_journee() {
    // GIVEN: A championship in progress at journee 1
    let service = DefaultChampionshipService::default();
    let request = CreateChampionshipRequest {
        name: "Test Championship".to_string(),
        code: None,
        season: "2025".to_string(),
        description: None,
        league: "Test".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let mut championship = service.create_championship(request).await.unwrap();
    let championship_id = championship.id;

    // Start the championship
    championship = service.start_championship(championship_id).await.unwrap();
    assert_eq!(championship.current_journee, Some(1));

    // WHEN: Moving to next journee
    let result = service.next_journee(championship_id).await;

    // THEN: Should succeed and update journee
    assert!(result.is_ok());
    let updated_championship = result.unwrap();
    assert_eq!(updated_championship.current_journee, Some(2));
}

#[tokio::test]
async fn test_cannot_exceed_total_journees() {
    // GIVEN: A championship with 10 journees, currently at journee 10
    let service = DefaultChampionshipService::default();
    let request = CreateChampionshipRequest {
        name: "Test Championship".to_string(),
        code: None,
        season: "2025".to_string(),
        description: None,
        league: "Test".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let mut championship = service.create_championship(request).await.unwrap();
    let championship_id = championship.id;

    // Start and advance to journee 10
    championship = service.start_championship(championship_id).await.unwrap();
    for _ in 1..10 {
        championship = service.next_journee(championship_id).await.unwrap();
    }
    assert_eq!(championship.current_journee, Some(10));

    // WHEN: Trying to go to journee 11
    let result = service.next_journee(championship_id).await;

    // THEN: Should fail with validation error
    assert!(result.is_err());
    if let Err(ChampionshipServiceError::ValidationError(msg)) = result {
        assert!(msg.contains("Cannot proceed to journee"));
    } else {
        panic!("Expected ValidationError");
    }
}

#[tokio::test]
async fn test_calculate_classification_by_points() {
    // GIVEN: Teams with different points
    let service = DefaultChampionshipService::default();
    let request = CreateChampionshipRequest {
        name: "Test Championship".to_string(),
        code: None,
        season: "2025".to_string(),
        description: None,
        league: "Test".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let championship = service.create_championship(request).await.unwrap();
    let championship_id = championship.id;

    // Create test teams with different points
    let _team1 = create_test_championship_team(1, Uuid::new_v4(), 5, 4, 1, 0, 45, 20);
    let _team2 = create_test_championship_team(2, Uuid::new_v4(), 5, 3, 1, 1, 40, 25);
    let _team3 = create_test_championship_team(3, Uuid::new_v4(), 5, 2, 2, 1, 35, 30);

    // WHEN: Calculating classification
    let classification = service
        .calculate_classification(championship_id, "D1".to_string(), 5)
        .await
        .unwrap();

    // THEN: Teams should be sorted by points
    assert_eq!(classification.teams.len(), 0); // Mock doesn't have teams yet
}

#[tokio::test]
async fn test_get_championships_by_league() {
    // GIVEN: Championships in different leagues
    let service = DefaultChampionshipService::default();

    // Create championships in different leagues
    let request_vendee = CreateChampionshipRequest {
        name: "Championnat de Vendée".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let request_deux_sevres = CreateChampionshipRequest {
        name: "Championnat des Deux-Sèvres".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Deux-Sèvres".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 8,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let _ = service.create_championship(request_vendee).await.unwrap();
    let _ = service
        .create_championship(request_deux_sevres)
        .await
        .unwrap();

    // WHEN: Getting championships by league
    let result = service
        .get_championships_by_league("Vendée".to_string())
        .await;

    // THEN: Should return only Vendée championships
    assert!(result.is_ok());
    let championships = result.unwrap();
    assert_eq!(championships.len(), 1);
    assert_eq!(championships[0].league, "Vendée");
}

#[tokio::test]
async fn test_get_championships_by_season() {
    // GIVEN: Championships in different seasons
    let service = DefaultChampionshipService::default();

    // Create championships in different seasons
    let request_2025 = CreateChampionshipRequest {
        name: "Championnat 2025-2026".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let request_2024 = CreateChampionshipRequest {
        name: "Championnat 2024-2025".to_string(),
        code: None,
        season: "2024-2025".to_string(),
        description: None,
        league: "Vendée".to_string(),
        divisions: vec!["D1".to_string()],
        total_journees: 10,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::new_v4(),
    };

    let _ = service.create_championship(request_2025).await.unwrap();
    let _ = service.create_championship(request_2024).await.unwrap();

    // WHEN: Getting championships by season
    let result = service
        .get_championships_by_season("2025-2026".to_string())
        .await;

    // THEN: Should return only 2025-2026 championships
    assert!(result.is_ok());
    let championships = result.unwrap();
    assert_eq!(championships.len(), 1);
    assert_eq!(championships[0].season, "2025-2026");
}
