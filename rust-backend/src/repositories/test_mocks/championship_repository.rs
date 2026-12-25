//! Mock de `ChampionshipRepository` pour les tests unitaires.
//!
//! Sorti du repository de production : compilé uniquement via
//! `#[cfg(test)] pub mod test_mocks;` dans `repositories/mod.rs`.

use async_trait::async_trait;
use palet_shared::{
    Championship, ChampionshipClassification, ChampionshipTeam, CompetitionStatus,
    CreateChampionshipRequest, UpdateChampionshipRequest,
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::championship_repository::ChampionshipRepository;

/// Mock implementation of ChampionshipRepository for testing
#[derive(Clone, Default)]
pub struct MockChampionshipRepository {
    pub championships: std::sync::Arc<std::sync::Mutex<Vec<Championship>>>,
    pub classifications: std::sync::Arc<std::sync::Mutex<Vec<ChampionshipClassification>>>,
    pub should_fail: bool,
}

impl MockChampionshipRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_championships(championships: Vec<Championship>) -> Self {
        Self {
            championships: std::sync::Arc::new(std::sync::Mutex::new(championships)),
            ..Default::default()
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_championship(&mut self, championship: Championship) {
        self.championships.lock().unwrap().push(championship);
    }
}

#[async_trait]
impl ChampionshipRepository for MockChampionshipRepository {
    async fn create_championship(
        &self,
        request: CreateChampionshipRequest,
    ) -> Result<Championship, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let championship = Championship {
            id: Uuid::new_v4(),
            name: request.name,
            code: request.code,
            season: request.season,
            description: request.description,
            league: request.league,
            divisions: request.divisions,
            total_journees: request.total_journees,
            journee_duration: request.journee_duration,
            classification_rules: request.classification_rules,
            status: CompetitionStatus::Pending,
            current_journee: None,
            current_phase: None,
            organizer_id: request.organizer_id,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };
        self.championships
            .lock()
            .unwrap()
            .push(championship.clone());

        Ok(championship)
    }

    async fn get_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Option<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .championships
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == championship_id)
            .cloned())
    }

    async fn get_championships(&self) -> Result<Vec<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.championships.lock().unwrap().clone())
    }

    async fn update_championship(
        &self,
        championship_id: Uuid,
        request: UpdateChampionshipRequest,
    ) -> Result<Option<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut championships = self.championships.lock().unwrap();
        if let Some(championship) = championships.iter_mut().find(|c| c.id == championship_id) {
            if let Some(name) = request.name {
                championship.name = name;
            }
            if let Some(code) = request.code {
                championship.code = Some(code);
            }
            if let Some(season) = request.season {
                championship.season = season;
            }
            if let Some(description) = request.description {
                championship.description = Some(description);
            }
            if let Some(league) = request.league {
                championship.league = league;
            }
            if let Some(divisions) = request.divisions {
                championship.divisions = divisions;
            }
            if let Some(total_journees) = request.total_journees {
                championship.total_journees = total_journees;
            }
            if let Some(journee_duration) = request.journee_duration {
                championship.journee_duration = Some(journee_duration);
            }
            if let Some(classification_rules) = request.classification_rules {
                championship.classification_rules = classification_rules;
            }
            if let Some(status) = request.status {
                championship.status = status;
            }
            if let Some(current_journee) = request.current_journee {
                championship.current_journee = Some(current_journee);
            }
            if let Some(current_phase) = request.current_phase {
                championship.current_phase = Some(current_phase);
            }

            championship.updated_at = OffsetDateTime::now_utc();

            Ok(Some(championship.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_championship(&self, championship_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .championships
            .lock()
            .unwrap()
            .iter()
            .position(|c| c.id == championship_id);
        Ok(index.is_some())
    }

    async fn get_championships_by_league(
        &self,
        league: String,
    ) -> Result<Vec<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .championships
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.league == league)
            .cloned()
            .collect())
    }

    async fn get_championships_by_season(
        &self,
        season: String,
    ) -> Result<Vec<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .championships
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.season == season)
            .cloned()
            .collect())
    }

    async fn get_championships_by_status(
        &self,
        status: CompetitionStatus,
    ) -> Result<Vec<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .championships
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.status == status)
            .cloned()
            .collect())
    }

    async fn get_championships_by_organizer(
        &self,
        organizer_id: Uuid,
    ) -> Result<Vec<Championship>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .championships
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.organizer_id == organizer_id)
            .cloned()
            .collect())
    }

    async fn start_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut championships = self.championships.lock().unwrap();
        if let Some(championship) = championships.iter_mut().find(|c| c.id == championship_id) {
            championship.status = CompetitionStatus::InProgress;
            championship.current_journee = Some(1);
            championship.updated_at = OffsetDateTime::now_utc();
            Ok(championship.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Championship with id {} not found",
                championship_id
            )))
        }
    }

    async fn next_journee(&self, championship_id: Uuid) -> Result<Championship, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut championships = self.championships.lock().unwrap();
        if let Some(championship) = championships.iter_mut().find(|c| c.id == championship_id) {
            let current_journee = championship.current_journee.unwrap_or(0);
            let next_journee = current_journee + 1;

            if next_journee > championship.total_journees {
                return Err(DatabaseError::ValidationError(format!(
                    "Cannot proceed to journee {}: championship only has {} journees",
                    next_journee, championship.total_journees
                )));
            }

            championship.current_journee = Some(next_journee);
            championship.updated_at = OffsetDateTime::now_utc();

            // If this is the last journee, mark as completed
            if next_journee == championship.total_journees {
                championship.status = CompetitionStatus::Completed;
                championship.current_phase = Some("finished".to_string());
            }

            Ok(championship.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Championship with id {} not found",
                championship_id
            )))
        }
    }

    async fn complete_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Championship, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut championships = self.championships.lock().unwrap();
        if let Some(championship) = championships.iter_mut().find(|c| c.id == championship_id) {
            championship.status = CompetitionStatus::Completed;
            championship.current_phase = Some("finished".to_string());
            championship.updated_at = OffsetDateTime::now_utc();
            Ok(championship.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Championship with id {} not found",
                championship_id
            )))
        }
    }

    async fn get_championship_classification(
        &self,
        _championship_id: Uuid,
        division: Option<String>,
    ) -> Result<Vec<ChampionshipClassification>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let classifications = {
            let all = self.classifications.lock().unwrap();
            if let Some(div) = &division {
                all.iter().filter(|c| c.division == *div).cloned().collect()
            } else {
                all.clone()
            }
        };

        Ok(classifications)
    }

    async fn update_championship_classification(
        &self,
        _championship_id: Uuid,
        division: String,
        classification: ChampionshipClassification,
    ) -> Result<ChampionshipClassification, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        // Find and update existing classification or add new one
        let mut classifications = self.classifications.lock().unwrap();
        if let Some(existing) = classifications
            .iter_mut()
            .find(|c| c.division == division && c.journee == classification.journee)
        {
            *existing = classification.clone();
        } else {
            classifications.push(classification.clone());
        }

        Ok(classification)
    }

    async fn add_team_to_championship(
        &self,
        _championship_id: Uuid,
        _team_id: Uuid,
        _division: String,
    ) -> Result<(), DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(())
    }

    async fn remove_team_from_championship(
        &self,
        _championship_id: Uuid,
        _team_id: Uuid,
    ) -> Result<(), DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(())
    }

    async fn get_championship_teams(
        &self,
        _championship_id: Uuid,
        _division: Option<String>,
    ) -> Result<Vec<ChampionshipTeam>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        // For mock, return empty vector
        Ok(Vec::new())
    }

    async fn validate_championship_registration(
        &self,
        _championship_id: Uuid,
        _team_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        // For mock, always return true
        Ok(true)
    }
}
