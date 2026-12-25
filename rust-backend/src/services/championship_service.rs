//! Championship Service - Business logic for championships
//!
//! This module provides the business logic for managing Palet Vendéen championships.
//! It implements the TDD harness requirements and integrates with the repository.

use async_trait::async_trait;
use palet_shared::{
    Championship, ChampionshipClassification, ChampionshipTeam, ClassificationPrimary,
    ClassificationSecondary, ClassificationTertiary, CompetitionStatus, CreateChampionshipRequest,
    TeamClassificationStatus, UpdateChampionshipRequest,
};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::{Database, DatabaseError};
use crate::repositories::championship_repository::ChampionshipRepository;

/// Validation métier d'une création de championnat (issue #49) : organisateur
/// existant (404) et unicité `(league, season, name)` (409). Les champs texte,
/// `divisions` et `total_journees` sont validés par
/// `CreateChampionshipRequest::validated`.
pub async fn validate_create_championship(
    db: &Database,
    req: &CreateChampionshipRequest,
) -> Result<(), DatabaseError> {
    match db.users.find_by_id(req.organizer_id).await? {
        Some(_) => {}
        None => {
            return Err(DatabaseError::NotFound(
                "Organisateur introuvable".to_string(),
            ))
        }
    }
    let existing = db
        .championships
        .get_championships_by_league(req.league.clone())
        .await?;
    if existing
        .iter()
        .any(|c| c.season == req.season && c.name == req.name)
    {
        return Err(DatabaseError::Conflict(format!(
            "Un championnat « {} » existe déjà pour {} en {}",
            req.name, req.league, req.season
        )));
    }
    Ok(())
}

// ============================================
// CHAMPIONSHIP SERVICE TRAIT (Interface)
// ============================================

/// Trait defining the interface for championship service operations
#[async_trait]
pub trait ChampionshipService {
    // CRUD Operations
    async fn create_championship(
        &self,
        request: CreateChampionshipRequest,
    ) -> Result<Championship, ChampionshipServiceError>;
    async fn get_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Option<Championship>, ChampionshipServiceError>;
    async fn get_championships(&self) -> Result<Vec<Championship>, ChampionshipServiceError>;
    async fn update_championship(
        &self,
        championship_id: Uuid,
        request: UpdateChampionshipRequest,
    ) -> Result<Option<Championship>, ChampionshipServiceError>;
    async fn delete_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<bool, ChampionshipServiceError>;

    // Query Operations
    async fn get_championships_by_league(
        &self,
        league: String,
    ) -> Result<Vec<Championship>, ChampionshipServiceError>;
    async fn get_championships_by_season(
        &self,
        season: String,
    ) -> Result<Vec<Championship>, ChampionshipServiceError>;
    async fn get_championships_by_status(
        &self,
        status: CompetitionStatus,
    ) -> Result<Vec<Championship>, ChampionshipServiceError>;

    // Lifecycle Operations
    async fn start_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError>;
    async fn next_journee(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError>;
    async fn complete_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError>;

    // Classification Operations
    async fn get_championship_classification(
        &self,
        championship_id: Uuid,
        division: Option<String>,
    ) -> Result<Vec<ChampionshipClassification>, ChampionshipServiceError>;
    async fn update_championship_classification(
        &self,
        championship_id: Uuid,
        division: String,
        classification: ChampionshipClassification,
    ) -> Result<ChampionshipClassification, ChampionshipServiceError>;
    async fn calculate_classification(
        &self,
        championship_id: Uuid,
        division: String,
        journee: i32,
    ) -> Result<ChampionshipClassification, ChampionshipServiceError>;

    // Team Operations
    async fn add_team_to_championship(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
        division: String,
    ) -> Result<(), ChampionshipServiceError>;
    async fn remove_team_from_championship(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
    ) -> Result<(), ChampionshipServiceError>;
    async fn get_championship_teams(
        &self,
        championship_id: Uuid,
        division: Option<String>,
    ) -> Result<Vec<ChampionshipTeam>, ChampionshipServiceError>;

    // Validation Operations
    async fn validate_championship_creation(
        &self,
        request: &CreateChampionshipRequest,
    ) -> Result<(), ChampionshipServiceError>;
    async fn validate_championship_registration(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
    ) -> Result<bool, ChampionshipServiceError>;

    // Palet Vendéen Specific Operations
    async fn create_palet_vendeen_championship(
        &self,
        name: String,
        season: String,
        league: String,
        divisions: Vec<String>,
        total_journees: i32,
        organizer_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError>;
}

// ============================================
// CHAMPIONSHIP SERVICE ERROR
// ============================================

/// Error type for championship service operations
#[derive(Debug, thiserror::Error)]
pub enum ChampionshipServiceError {
    #[error("Repository error: {0}")]
    RepositoryError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Championship not found: {0}")]
    NotFound(String),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    #[error("Classification error: {0}")]
    ClassificationError(String),
}

impl From<crate::db::DatabaseError> for ChampionshipServiceError {
    fn from(error: crate::db::DatabaseError) -> Self {
        match error {
            crate::db::DatabaseError::NotFound(msg) => ChampionshipServiceError::NotFound(msg),
            crate::db::DatabaseError::ValidationError(msg) => {
                ChampionshipServiceError::ValidationError(msg)
            }
            other => ChampionshipServiceError::RepositoryError(other.to_string()),
        }
    }
}

// ============================================
// CHAMPIONSHIP SERVICE (Implementation)
// ============================================

/// Service implementation for championship operations
#[derive(Clone)]
pub struct ChampionshipServiceImpl<T: ChampionshipRepository> {
    repository: Arc<T>,
}

impl<T: ChampionshipRepository> ChampionshipServiceImpl<T> {
    /// Create a new ChampionshipServiceImpl
    pub fn new(repository: Arc<T>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<T: ChampionshipRepository + Send + Sync> ChampionshipService for ChampionshipServiceImpl<T> {
    async fn create_championship(
        &self,
        request: CreateChampionshipRequest,
    ) -> Result<Championship, ChampionshipServiceError> {
        // Validate the request
        self.validate_championship_creation(&request).await?;

        // Create the championship
        let championship = self.repository.create_championship(request).await?;

        Ok(championship)
    }

    async fn get_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Option<Championship>, ChampionshipServiceError> {
        let championship = self.repository.get_championship(championship_id).await?;
        Ok(championship)
    }

    async fn get_championships(&self) -> Result<Vec<Championship>, ChampionshipServiceError> {
        let championships = self.repository.get_championships().await?;
        Ok(championships)
    }

    async fn update_championship(
        &self,
        championship_id: Uuid,
        request: UpdateChampionshipRequest,
    ) -> Result<Option<Championship>, ChampionshipServiceError> {
        let championship = self
            .repository
            .update_championship(championship_id, request)
            .await?;
        Ok(championship)
    }

    async fn delete_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<bool, ChampionshipServiceError> {
        let deleted = self.repository.delete_championship(championship_id).await?;
        Ok(deleted)
    }

    async fn get_championships_by_league(
        &self,
        league: String,
    ) -> Result<Vec<Championship>, ChampionshipServiceError> {
        let championships = self.repository.get_championships_by_league(league).await?;
        Ok(championships)
    }

    async fn get_championships_by_season(
        &self,
        season: String,
    ) -> Result<Vec<Championship>, ChampionshipServiceError> {
        let championships = self.repository.get_championships_by_season(season).await?;
        Ok(championships)
    }

    async fn get_championships_by_status(
        &self,
        status: CompetitionStatus,
    ) -> Result<Vec<Championship>, ChampionshipServiceError> {
        let championships = self.repository.get_championships_by_status(status).await?;
        Ok(championships)
    }

    async fn start_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError> {
        // Check if championship exists and is in pending state
        let championship = self.repository.get_championship(championship_id).await?;
        if let Some(championship) = championship {
            if championship.status != CompetitionStatus::Pending {
                return Err(ChampionshipServiceError::InvalidOperation(format!(
                    "Cannot start championship in state: {:?}",
                    championship.status
                )));
            }
        }

        let championship = self.repository.start_championship(championship_id).await?;
        Ok(championship)
    }

    async fn next_journee(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError> {
        let championship = self.repository.next_journee(championship_id).await?;
        Ok(championship)
    }

    async fn complete_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError> {
        let championship = self
            .repository
            .complete_championship(championship_id)
            .await?;
        Ok(championship)
    }

    async fn get_championship_classification(
        &self,
        championship_id: Uuid,
        division: Option<String>,
    ) -> Result<Vec<ChampionshipClassification>, ChampionshipServiceError> {
        let classifications = self
            .repository
            .get_championship_classification(championship_id, division)
            .await?;
        Ok(classifications)
    }

    async fn update_championship_classification(
        &self,
        championship_id: Uuid,
        division: String,
        classification: ChampionshipClassification,
    ) -> Result<ChampionshipClassification, ChampionshipServiceError> {
        let classification = self
            .repository
            .update_championship_classification(championship_id, division, classification)
            .await?;
        Ok(classification)
    }

    async fn calculate_classification(
        &self,
        championship_id: Uuid,
        division: String,
        journee: i32,
    ) -> Result<ChampionshipClassification, ChampionshipServiceError> {
        // Get all teams in the championship for this division
        let teams = self
            .repository
            .get_championship_teams(championship_id, Some(division.clone()))
            .await?;

        // Get the championship to get classification rules
        let championship = self.repository.get_championship(championship_id).await?;
        if championship.is_some() {
            // Sort teams based on classification rules
            let mut sorted_teams = teams.clone();
            sorted_teams.sort_by(|a, b| {
                // Primary: Points (descending)
                b.stats
                    .points
                    .cmp(&a.stats.points)
                    // Secondary: Diff (descending)
                    .then_with(|| b.stats.diff.cmp(&a.stats.diff))
                    // Tertiary: Points For (descending)
                    .then_with(|| b.stats.points_for.cmp(&a.stats.points_for))
            });

            // Update positions
            let mut teams_with_positions = Vec::new();
            for (index, mut team) in sorted_teams.into_iter().enumerate() {
                team.position = (index + 1) as i32;

                // Determine status based on position
                // For Palet Vendéen: Top teams qualify, bottom teams might be relegated
                let status = if team.position <= 4 {
                    TeamClassificationStatus::Qualified
                } else if team.position >= teams.len() as i32 - 2 {
                    TeamClassificationStatus::Relegated
                } else {
                    TeamClassificationStatus::Safe
                };

                team.status = status;
                teams_with_positions.push(team);
            }

            let classification = ChampionshipClassification {
                division,
                journee,
                updated_at: OffsetDateTime::now_utc(),
                teams: teams_with_positions,
            };

            Ok(classification)
        } else {
            Err(ChampionshipServiceError::NotFound(format!(
                "Championship with id {} not found",
                championship_id
            )))
        }
    }

    async fn add_team_to_championship(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
        division: String,
    ) -> Result<(), ChampionshipServiceError> {
        // Validate registration
        let can_register = self
            .repository
            .validate_championship_registration(championship_id, team_id)
            .await?;

        if !can_register {
            return Err(ChampionshipServiceError::ValidationError(
                "Team cannot be registered to this championship".to_string(),
            ));
        }

        self.repository
            .add_team_to_championship(championship_id, team_id, division)
            .await?;

        Ok(())
    }

    async fn remove_team_from_championship(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
    ) -> Result<(), ChampionshipServiceError> {
        self.repository
            .remove_team_from_championship(championship_id, team_id)
            .await?;

        Ok(())
    }

    async fn get_championship_teams(
        &self,
        championship_id: Uuid,
        division: Option<String>,
    ) -> Result<Vec<ChampionshipTeam>, ChampionshipServiceError> {
        let teams = self
            .repository
            .get_championship_teams(championship_id, division)
            .await?;
        Ok(teams)
    }

    async fn validate_championship_creation(
        &self,
        request: &CreateChampionshipRequest,
    ) -> Result<(), ChampionshipServiceError> {
        // Validate required fields
        if request.name.is_empty() {
            return Err(ChampionshipServiceError::ValidationError(
                "Championship name cannot be empty".to_string(),
            ));
        }

        if request.season.is_empty() {
            return Err(ChampionshipServiceError::ValidationError(
                "Championship season cannot be empty".to_string(),
            ));
        }

        if request.league.is_empty() {
            return Err(ChampionshipServiceError::ValidationError(
                "Championship league cannot be empty".to_string(),
            ));
        }

        if request.divisions.is_empty() {
            return Err(ChampionshipServiceError::ValidationError(
                "Championship must have at least one division".to_string(),
            ));
        }

        if request.total_journees <= 0 {
            return Err(ChampionshipServiceError::ValidationError(
                "Championship must have at least one journee".to_string(),
            ));
        }

        Ok(())
    }

    async fn validate_championship_registration(
        &self,
        championship_id: Uuid,
        team_id: Uuid,
    ) -> Result<bool, ChampionshipServiceError> {
        let can_register = self
            .repository
            .validate_championship_registration(championship_id, team_id)
            .await?;

        Ok(can_register)
    }

    async fn create_palet_vendeen_championship(
        &self,
        name: String,
        season: String,
        league: String,
        divisions: Vec<String>,
        total_journees: i32,
        organizer_id: Uuid,
    ) -> Result<Championship, ChampionshipServiceError> {
        // Create a championship with Palet Vendéen standard rules
        let request = CreateChampionshipRequest {
            name,
            code: Some(format!("{}-{}", league, season).to_uppercase()),
            season: season.clone(),
            description: Some(format!(
                "Championnat de {} de Palet Vendéen - Saison {}",
                league, season
            )),
            league,
            divisions,
            total_journees,
            journee_duration: Some("1 journée".to_string()),
            classification_rules: palet_shared::ClassificationRules {
                primary: ClassificationPrimary::Points,
                secondary: ClassificationSecondary::Diff,
                tertiary: ClassificationTertiary::PointsFor,
            },
            organizer_id,
        };

        let championship = self.create_championship(request).await?;
        Ok(championship)
    }
}

#[cfg(test)]
mod tests;
