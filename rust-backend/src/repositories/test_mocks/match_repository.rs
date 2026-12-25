//! Mock de `MatchRepository` pour les tests unitaires.
//!
//! Sorti du repository de production : compilé uniquement via
//! `#[cfg(test)] pub mod test_mocks;` dans `repositories/mod.rs`.

use async_trait::async_trait;
use palet_shared::{
    CreateMatchRequest, MancheScore, Match, MatchStatus, MatchWinner, UpdateMatchRequest,
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::match_repository::MatchRepository;

/// Mock implementation of MatchRepository for testing
#[derive(Clone, Default)]
pub struct MockMatchRepository {
    pub matches: std::sync::Arc<std::sync::Mutex<Vec<Match>>>,
    pub should_fail: bool,
}

impl MockMatchRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_matches(matches: Vec<Match>) -> Self {
        Self {
            matches: std::sync::Arc::new(std::sync::Mutex::new(matches)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_match(&mut self, match_obj: Match) {
        self.matches.lock().unwrap().push(match_obj);
    }
}

#[async_trait]
impl MatchRepository for MockMatchRepository {
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let match_obj = Match {
            id: Uuid::new_v4(),
            competition_id: request.competition_id,
            competition_type: request.competition_type,
            journee: request.journee,
            phase: request.phase,
            round: request.round,
            team1_id: request.team1_id,
            team2_id: request.team2_id,
            team1_score: None,
            team2_score: None,
            winner: None,
            manches: None,
            best_of: request.best_of,
            current_manche: Some(0),
            current_scores: Some(palet_shared::CurrentScores {
                team1: 0,
                team2: 0,
                manche: 0,
            }),
            status: MatchStatus::Scheduled,
            verified: false,
            verified_by: None,
            verified_at: None,
            date: request.date,
            time: None,
            location: request.location,
            duration: None,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
            started_at: None,
            ended_at: None,
        };

        self.matches.lock().unwrap().push(match_obj.clone());

        Ok(match_obj)
    }

    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .find(|m| m.id == match_id)
            .cloned())
    }

    async fn get_matches(&self) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.matches.lock().unwrap().clone())
    }

    async fn get_matches_by_competition(
        &self,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.competition_id == competition_id)
            .cloned()
            .collect())
    }

    async fn get_matches_by_status(
        &self,
        status: MatchStatus,
    ) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.status == status)
            .cloned()
            .collect())
    }

    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        // Find and update the match
        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            if let Some(team1_score) = request.team1_score {
                match_obj.team1_score = Some(team1_score);
            }
            if let Some(team2_score) = request.team2_score {
                match_obj.team2_score = Some(team2_score);
            }
            if let Some(status) = request.status {
                match_obj.status = status;
            }
            if let Some(winner) = request.winner {
                match_obj.winner = Some(winner);
            }
            if let Some(verified) = request.verified {
                match_obj.verified = verified;
            }
            match_obj.updated_at = OffsetDateTime::now_utc();

            Ok(Some(match_obj.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_match(&self, match_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .matches
            .lock()
            .unwrap()
            .iter()
            .position(|m| m.id == match_id);
        Ok(index.is_some())
    }

    async fn start_match(&self, match_id: Uuid) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            match_obj.status = MatchStatus::InProgress;
            match_obj.started_at = Some(OffsetDateTime::now_utc());
            match_obj.updated_at = OffsetDateTime::now_utc();
            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn complete_match(
        &self,
        match_id: Uuid,
        winner: MatchWinner,
    ) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            match_obj.status = MatchStatus::Completed;
            match_obj.winner = Some(winner);
            match_obj.ended_at = Some(OffsetDateTime::now_utc());
            match_obj.updated_at = OffsetDateTime::now_utc();
            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn add_manche(
        &self,
        match_id: Uuid,
        manche: MancheScore,
    ) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            let mut manches = match_obj.manches.clone().unwrap_or_default();

            // Check if manche number already exists
            let current_manche = manche.number;
            if let Some(existing) = manches.iter_mut().find(|m| m.number == manche.number) {
                *existing = manche;
            } else {
                manches.push(manche);
            }
            manches.sort_by_key(|m| m.number);

            let team1_total: i32 = manches.iter().map(|m| m.team1).sum();
            let team2_total: i32 = manches.iter().map(|m| m.team2).sum();

            match_obj.manches = Some(manches);
            match_obj.current_manche = Some(current_manche);
            match_obj.current_scores = Some(palet_shared::CurrentScores {
                team1: team1_total,
                team2: team2_total,
                manche: current_manche,
            });
            match_obj.team1_score = Some(team1_total);
            match_obj.team2_score = Some(team2_total);
            match_obj.updated_at = OffsetDateTime::now_utc();

            // Check if match is completed (13 or 15 points)
            let best_of = match_obj.best_of.unwrap_or(13);
            if team1_total >= best_of || team2_total >= best_of {
                match_obj.status = MatchStatus::Completed;
                match_obj.winner = if team1_total >= best_of {
                    Some(MatchWinner::Team1)
                } else {
                    Some(MatchWinner::Team2)
                };
                match_obj.ended_at = Some(OffsetDateTime::now_utc());
            }

            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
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
    ) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            if let Some(manches) = &mut match_obj.manches {
                if let Some(manche) = manches.iter_mut().find(|m| m.number == manche_number) {
                    manche.team1 = team1_score;
                    manche.team2 = team2_score;
                }
            }

            // Recalculate scores
            let team1_total: i32 = match_obj
                .manches
                .as_ref()
                .map_or(0, |m| m.iter().map(|m| m.team1).sum());
            let team2_total: i32 = match_obj
                .manches
                .as_ref()
                .map_or(0, |m| m.iter().map(|m| m.team2).sum());

            match_obj.team1_score = Some(team1_total);
            match_obj.team2_score = Some(team2_total);
            match_obj.updated_at = OffsetDateTime::now_utc();

            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn verify_match(
        &self,
        match_id: Uuid,
        verifier_id: Uuid,
    ) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            match_obj.verified = true;
            match_obj.verified_by = Some(verifier_id);
            match_obj.verified_at = Some(OffsetDateTime::now_utc());
            match_obj.updated_at = OffsetDateTime::now_utc();
            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn unverify_match(&self, match_id: Uuid) -> Result<Match, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut matches = self.matches.lock().unwrap();
        if let Some(match_obj) = matches.iter_mut().find(|m| m.id == match_id) {
            match_obj.verified = false;
            match_obj.verified_by = None;
            match_obj.verified_at = None;
            match_obj.updated_at = OffsetDateTime::now_utc();
            Ok(match_obj.clone())
        } else {
            Err(DatabaseError::NotFound(format!(
                "Match with id {} not found",
                match_id
            )))
        }
    }

    async fn get_matches_by_date_range(
        &self,
        _start_date: time::OffsetDateTime,
        _end_date: time::OffsetDateTime,
    ) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.matches.lock().unwrap().clone())
    }

    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.team1_id == team_id || m.team2_id == team_id)
            .cloned()
            .collect())
    }

    async fn get_matches_by_journee(
        &self,
        journee: i32,
        competition_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.journee == Some(journee) && m.competition_id == competition_id)
            .cloned()
            .collect())
    }

    async fn get_championship_matches(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        self.get_matches_by_competition(championship_id).await
    }

    async fn get_completed_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .matches
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.competition_id == championship_id && m.status == MatchStatus::Completed)
            .cloned()
            .collect())
    }
}
