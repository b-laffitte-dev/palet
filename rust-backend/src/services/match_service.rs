//! Match Service - Business logic for matches
//!
//! This module provides the business logic for managing Palet Vendéen matches.
//! It implements the TDD harness requirements and integrates with the repository.

use async_trait::async_trait;
use palet_shared::{
    CreateMatchRequest, MancheScore, Match, MatchStatus, MatchWinner, UpdateMatchRequest,
};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::repositories::match_repository::MatchRepository;

// ============================================
// MATCH SERVICE TRAIT (Interface)
// ============================================

/// Trait defining the interface for match service operations
#[async_trait]
pub trait MatchService {
    // CRUD Operations
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, MatchServiceError>;
    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, MatchServiceError>;
    async fn get_matches(&self) -> Result<Vec<Match>, MatchServiceError>;
    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, MatchServiceError>;
    async fn delete_match(&self, match_id: Uuid) -> Result<bool, MatchServiceError>;

    // Match Lifecycle Operations
    async fn start_match(&self, match_id: Uuid) -> Result<Match, MatchServiceError>;
    async fn complete_match(
        &self,
        match_id: Uuid,
        winner: MatchWinner,
    ) -> Result<Match, MatchServiceError>;

    // Manche Operations (Palet Vendéen specific)
    async fn add_manche(
        &self,
        match_id: Uuid,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<Match, MatchServiceError>;
    async fn update_manche(
        &self,
        match_id: Uuid,
        manche_number: i32,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<Match, MatchServiceError>;

    // Verification Operations
    async fn verify_match(
        &self,
        match_id: Uuid,
        verifier_id: Uuid,
    ) -> Result<Match, MatchServiceError>;
    async fn unverify_match(&self, match_id: Uuid) -> Result<Match, MatchServiceError>;

    // Query Operations
    async fn get_matches_by_competition(
        &self,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError>;
    async fn get_matches_by_status(
        &self,
        status: MatchStatus,
    ) -> Result<Vec<Match>, MatchServiceError>;
    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, MatchServiceError>;
    async fn get_matches_by_journee(
        &self,
        journee: i32,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError>;

    // Championship-specific operations
    async fn get_championship_matches(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError>;
    async fn get_completed_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError>;

    // Palet Vendéen Rules Validation
    async fn validate_match_creation(
        &self,
        request: &CreateMatchRequest,
    ) -> Result<(), MatchServiceError>;
    async fn validate_manche_score(
        &self,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<(), MatchServiceError>;
    async fn check_match_completion(&self, match_obj: &Match) -> Result<bool, MatchServiceError>;
}

// ============================================
// MATCH SERVICE ERROR
// ============================================

/// Error type for match service operations
#[derive(Debug, thiserror::Error)]
pub enum MatchServiceError {
    #[error("Repository error: {0}")]
    RepositoryError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Match not found: {0}")]
    NotFound(String),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    #[error("Rule violation: {0}")]
    RuleViolation(String),
}

impl From<crate::db::DatabaseError> for MatchServiceError {
    fn from(error: crate::db::DatabaseError) -> Self {
        match error {
            crate::db::DatabaseError::NotFound(msg) => MatchServiceError::NotFound(msg),
            crate::db::DatabaseError::ValidationError(msg) => {
                MatchServiceError::ValidationError(msg)
            }
            other => MatchServiceError::RepositoryError(other.to_string()),
        }
    }
}

// ============================================
// MATCH SERVICE (Implementation)
// ============================================

/// Service implementation for match operations
#[derive(Clone)]
pub struct MatchServiceImpl<T: MatchRepository> {
    repository: Arc<T>,
}

impl<T: MatchRepository> MatchServiceImpl<T> {
    /// Create a new MatchServiceImpl
    pub fn new(repository: Arc<T>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<T: MatchRepository + Send + Sync> MatchService for MatchServiceImpl<T> {
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, MatchServiceError> {
        // Validate the request
        self.validate_match_creation(&request).await?;

        // Create the match
        let match_obj = self.repository.create_match(request).await?;

        Ok(match_obj)
    }

    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, MatchServiceError> {
        let match_obj = self.repository.get_match(match_id).await?;
        Ok(match_obj)
    }

    async fn get_matches(&self) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self.repository.get_matches().await?;
        Ok(matches)
    }

    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, MatchServiceError> {
        let match_obj = self.repository.update_match(match_id, request).await?;
        Ok(match_obj)
    }

    async fn delete_match(&self, match_id: Uuid) -> Result<bool, MatchServiceError> {
        let deleted = self.repository.delete_match(match_id).await?;
        Ok(deleted)
    }

    async fn start_match(&self, match_id: Uuid) -> Result<Match, MatchServiceError> {
        // Check if match exists and is in scheduled state
        let match_obj = self.repository.get_match(match_id).await?;
        if let Some(match_obj) = match_obj {
            if match_obj.status != MatchStatus::Scheduled {
                return Err(MatchServiceError::InvalidOperation(format!(
                    "Cannot start match in state: {:?}",
                    match_obj.status
                )));
            }
        }

        let match_obj = self.repository.start_match(match_id).await?;
        Ok(match_obj)
    }

    async fn complete_match(
        &self,
        match_id: Uuid,
        winner: MatchWinner,
    ) -> Result<Match, MatchServiceError> {
        // Check if match exists and is in progress
        let match_obj = self.repository.get_match(match_id).await?;
        if let Some(match_obj) = match_obj {
            if match_obj.status != MatchStatus::InProgress {
                return Err(MatchServiceError::InvalidOperation(format!(
                    "Cannot complete match in state: {:?}",
                    match_obj.status
                )));
            }
        }

        let match_obj = self.repository.complete_match(match_id, winner).await?;
        Ok(match_obj)
    }

    async fn add_manche(
        &self,
        match_id: Uuid,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<Match, MatchServiceError> {
        // Validate manche score
        self.validate_manche_score(team1_score, team2_score).await?;

        // Get current match to determine next manche number
        let match_obj = self.repository.get_match(match_id).await?;
        if let Some(match_obj) = match_obj {
            let next_manche_number = match_obj.current_manche.map_or(1, |n| n + 1);

            let manche = MancheScore {
                number: next_manche_number,
                team1: team1_score,
                team2: team2_score,
                winner: if team1_score > team2_score {
                    Some(MatchWinner::Team1)
                } else if team2_score > team1_score {
                    Some(MatchWinner::Team2)
                } else {
                    None // Draw in manche (shouldn't happen in Palet)
                },
            };

            let match_obj = self.repository.add_manche(match_id, manche).await?;
            Ok(match_obj)
        } else {
            Err(MatchServiceError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn update_manche(
        &self,
        match_id: Uuid,
        manche_number: i32,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<Match, MatchServiceError> {
        // Validate manche score
        self.validate_manche_score(team1_score, team2_score).await?;

        let match_obj = self
            .repository
            .update_manche(match_id, manche_number, team1_score, team2_score)
            .await?;
        Ok(match_obj)
    }

    async fn verify_match(
        &self,
        match_id: Uuid,
        verifier_id: Uuid,
    ) -> Result<Match, MatchServiceError> {
        let match_obj = self.repository.verify_match(match_id, verifier_id).await?;
        Ok(match_obj)
    }

    async fn unverify_match(&self, match_id: Uuid) -> Result<Match, MatchServiceError> {
        let match_obj = self.repository.unverify_match(match_id).await?;
        Ok(match_obj)
    }

    async fn get_matches_by_competition(
        &self,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self
            .repository
            .get_matches_by_competition(competition_id)
            .await?;
        Ok(matches)
    }

    async fn get_matches_by_status(
        &self,
        status: MatchStatus,
    ) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self.repository.get_matches_by_status(status).await?;
        Ok(matches)
    }

    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self.repository.get_matches_by_team(team_id).await?;
        Ok(matches)
    }

    async fn get_matches_by_journee(
        &self,
        journee: i32,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self
            .repository
            .get_matches_by_journee(journee, competition_id)
            .await?;
        Ok(matches)
    }

    async fn get_championship_matches(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self
            .repository
            .get_championship_matches(championship_id)
            .await?;
        Ok(matches)
    }

    async fn get_completed_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, MatchServiceError> {
        let matches = self
            .repository
            .get_completed_matches_by_championship(championship_id)
            .await?;
        Ok(matches)
    }

    async fn validate_match_creation(
        &self,
        request: &CreateMatchRequest,
    ) -> Result<(), MatchServiceError> {
        // Validate required fields
        if request.team1_id == request.team2_id {
            return Err(MatchServiceError::ValidationError(
                "Team1 and Team2 cannot be the same".to_string(),
            ));
        }

        // Validate best_of value (13 or 15 for Palet Vendéen)
        if let Some(best_of) = request.best_of {
            if best_of != 13 && best_of != 15 {
                return Err(MatchServiceError::ValidationError(format!(
                    "best_of must be 13 or 15 for Palet Vendéen, got {}",
                    best_of
                )));
            }
        }

        // Validate date is in the future or today (with a small tolerance
        // for the elapsed time between the caller capturing `now` and this check)
        if request.date < OffsetDateTime::now_utc() - time::Duration::seconds(1) {
            return Err(MatchServiceError::ValidationError(
                "Match date cannot be in the past".to_string(),
            ));
        }

        Ok(())
    }

    async fn validate_manche_score(
        &self,
        team1_score: i32,
        team2_score: i32,
    ) -> Result<(), MatchServiceError> {
        // Validate scores are non-negative
        if team1_score < 0 || team2_score < 0 {
            return Err(MatchServiceError::ValidationError(
                "Scores cannot be negative".to_string(),
            ));
        }

        // Validate scores are within valid range (0-6 for doublette)
        if team1_score > 6 || team2_score > 6 {
            return Err(MatchServiceError::ValidationError(format!(
                "Scores cannot exceed 6 per manche (got {} and {})",
                team1_score, team2_score
            )));
        }

        // In Palet Vendéen, a manche cannot be a draw (one team must have more points)
        // However, we allow it for now as the database might store it
        // The business logic will handle the winner determination

        Ok(())
    }

    async fn check_match_completion(&self, match_obj: &Match) -> Result<bool, MatchServiceError> {
        let team1_score = match_obj.team1_score.unwrap_or(0);
        let team2_score = match_obj.team2_score.unwrap_or(0);
        let best_of = match_obj.best_of.unwrap_or(13);

        // Check if either team has reached the required points
        if team1_score >= best_of || team2_score >= best_of {
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests;
