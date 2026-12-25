use super::*;
use palet_shared::CompetitionType;

use crate::repositories::test_mocks::match_repository::MockMatchRepository;

// ============================================
// DEFAULT MATCH SERVICE (with Mock Repository)
// ============================================

/// Default match service with mock repository for testing
type DefaultMatchService = MatchServiceImpl<MockMatchRepository>;

impl Default for DefaultMatchService {
    fn default() -> Self {
        Self::new(Arc::new(MockMatchRepository::new()))
    }
}

// ============================================
// UNIT TESTS
// ============================================

#[tokio::test]
async fn test_create_match_with_valid_data() {
    // GIVEN: A valid match request
    let request = CreateMatchRequest {
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Tournament,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        date: OffsetDateTime::now_utc(),
        location: Some("Salle des Essarts".to_string()),
        journee: Some(1),
        phase: None,
        round: None,
        best_of: Some(13),
    };

    // WHEN: Creating a match with mock service
    let service = DefaultMatchService::default();
    let result = service.create_match(request).await;

    // THEN: Should succeed
    assert!(result.is_ok());
    let match_obj = result.unwrap();
    assert_eq!(match_obj.competition_type, CompetitionType::Tournament);
    assert_eq!(match_obj.best_of, Some(13));
    assert_eq!(match_obj.status, MatchStatus::Scheduled);
}

#[tokio::test]
async fn test_create_match_with_invalid_teams() {
    // GIVEN: A request with same team1 and team2
    let team_id = Uuid::new_v4();
    let request = CreateMatchRequest {
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Tournament,
        team1_id: team_id,
        team2_id: team_id, // Same team - invalid
        date: OffsetDateTime::now_utc(),
        location: Some("Salle des Essarts".to_string()),
        journee: Some(1),
        phase: None,
        round: None,
        best_of: Some(13),
    };

    // WHEN: Creating a match
    let service = DefaultMatchService::default();
    let result = service.create_match(request).await;

    // THEN: Should fail with validation error
    assert!(result.is_err());
    if let Err(MatchServiceError::ValidationError(msg)) = result {
        assert!(msg.contains("Team1 and Team2 cannot be the same"));
    } else {
        panic!("Expected ValidationError");
    }
}

#[tokio::test]
async fn test_validate_manche_score_valid() {
    // GIVEN: Valid manche scores
    let service = DefaultMatchService::default();

    // WHEN: Validating scores
    let result = service.validate_manche_score(3, 1).await;

    // THEN: Should succeed
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_validate_manche_score_negative() {
    // GIVEN: Negative score
    let service = DefaultMatchService::default();

    // WHEN: Validating negative score
    let result = service.validate_manche_score(-1, 3).await;

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(MatchServiceError::ValidationError(msg)) = result {
        assert!(msg.contains("negative"));
    } else {
        panic!("Expected ValidationError");
    }
}

#[tokio::test]
async fn test_validate_manche_score_too_high() {
    // GIVEN: Score exceeding maximum (6)
    let service = DefaultMatchService::default();

    // WHEN: Validating too high score
    let result = service.validate_manche_score(7, 0).await;

    // THEN: Should fail
    assert!(result.is_err());
    if let Err(MatchServiceError::ValidationError(msg)) = result {
        assert!(msg.contains("cannot exceed 6"));
    } else {
        panic!("Expected ValidationError");
    }
}

#[tokio::test]
async fn test_add_manche_to_match() {
    // GIVEN: A match in progress
    let service = DefaultMatchService::default();
    let team1_id = Uuid::new_v4();
    let team2_id = Uuid::new_v4();

    // Create a match
    let request = CreateMatchRequest {
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        team1_id,
        team2_id,
        date: OffsetDateTime::now_utc(),
        location: Some("Test Location".to_string()),
        journee: Some(1),
        phase: None,
        round: None,
        best_of: Some(13),
    };

    let match_obj = service.create_match(request).await.unwrap();
    let match_id = match_obj.id;

    // Start the match
    let _ = service.start_match(match_id).await.unwrap();

    // WHEN: Adding a manche
    let result = service.add_manche(match_id, 3, 1).await;

    // THEN: Should succeed and update match
    assert!(result.is_ok());
    let updated_match = result.unwrap();
    assert_eq!(updated_match.current_manche, Some(1));
    assert_eq!(updated_match.team1_score, Some(3));
    assert_eq!(updated_match.team2_score, Some(1));
}

#[tokio::test]
async fn test_check_match_completion_not_completed() {
    // GIVEN: A match with scores below best_of
    let match_obj = Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: Some(10),
        team2_score: Some(8),
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: Some(5),
        current_scores: None,
        status: MatchStatus::InProgress,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
        started_at: Some(OffsetDateTime::now_utc()),
        ended_at: None,
    };

    // WHEN: Checking completion
    let service = DefaultMatchService::default();
    let result = service.check_match_completion(&match_obj).await;

    // THEN: Should not be completed
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_check_match_completion_completed() {
    // GIVEN: A match with team1 reaching 13 points
    let match_obj = Match {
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
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: Some(5),
        current_scores: None,
        status: MatchStatus::InProgress,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
        started_at: Some(OffsetDateTime::now_utc()),
        ended_at: None,
    };

    // WHEN: Checking completion
    let service = DefaultMatchService::default();
    let result = service.check_match_completion(&match_obj).await;

    // THEN: Should be completed
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_check_match_completion_final_15_points() {
    // GIVEN: A final match requiring 15 points
    let match_obj = Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Tournament,
        journee: None,
        phase: Some("Finale".to_string()),
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: Some(15),
        team2_score: Some(12),
        winner: None,
        manches: None,
        best_of: Some(15),
        current_manche: Some(10),
        current_scores: None,
        status: MatchStatus::InProgress,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
        started_at: Some(OffsetDateTime::now_utc()),
        ended_at: None,
    };

    // WHEN: Checking completion
    let service = DefaultMatchService::default();
    let result = service.check_match_completion(&match_obj).await;

    // THEN: Should be completed (15 points reached)
    assert!(result.is_ok());
    assert!(result.unwrap());
}
