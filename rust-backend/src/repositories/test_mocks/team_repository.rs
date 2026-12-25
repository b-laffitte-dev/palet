//! Mock de `TeamRepository` pour les tests unitaires.
//!
//! Sorti du repository de production : compilé uniquement via
//! `#[cfg(test)] pub mod test_mocks;` dans `repositories/mod.rs`.

use async_trait::async_trait;
use palet_shared::{Team, TeamMember, TeamMemberRole, TeamMemberWithPlayer, TeamStats, TeamStatus};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::team_repository::TeamRepository;

/// Mock implementation of TeamRepository for testing
#[derive(Clone, Default)]
pub struct MockTeamRepository {
    pub teams: std::sync::Arc<std::sync::Mutex<Vec<Team>>>,
    pub should_fail: bool,
}

impl MockTeamRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_teams(teams: Vec<Team>) -> Self {
        Self {
            teams: std::sync::Arc::new(std::sync::Mutex::new(teams)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_team(&mut self, team: Team) {
        self.teams.lock().unwrap().push(team);
    }
}

#[async_trait]
impl TeamRepository for MockTeamRepository {
    async fn create_team(
        &self,
        name: String,
        club_id: Uuid,
        division_id: Option<Uuid>,
        captain_id: Option<Uuid>,
    ) -> Result<Team, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let team = Team {
            id: Uuid::new_v4(),
            name,
            club_id,
            division_id,
            captain_id,
            logo: None,
            stats: TeamStats::default(),
            status: TeamStatus::Active,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        Ok(team)
    }

    async fn get_team(&self, team_id: Uuid) -> Result<Option<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id == team_id)
            .cloned())
    }

    async fn get_teams(&self) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.teams.lock().unwrap().clone())
    }

    async fn update_team(
        &self,
        team_id: Uuid,
        name: Option<String>,
        division_id: Option<Option<Uuid>>,
        captain_id: Option<Uuid>,
        stats: Option<TeamStats>,
        status: Option<TeamStatus>,
    ) -> Result<Option<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut teams = self.teams.lock().unwrap();
        if let Some(team) = teams.iter_mut().find(|t| t.id == team_id) {
            if let Some(name) = name {
                team.name = name;
            }
            if let Some(div_id) = division_id {
                team.division_id = div_id;
            }
            if let Some(captain_id) = captain_id {
                team.captain_id = Some(captain_id);
            }
            if let Some(stats) = stats {
                team.stats = stats;
            }
            if let Some(status) = status {
                team.status = status;
            }

            team.updated_at = OffsetDateTime::now_utc();

            Ok(Some(team.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_team(&self, team_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .teams
            .lock()
            .unwrap()
            .iter()
            .position(|t| t.id == team_id);
        Ok(index.is_some())
    }

    async fn get_teams_by_club(&self, club_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.club_id == club_id)
            .cloned()
            .collect())
    }

    async fn get_teams_by_division(&self, division_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.division_id == Some(division_id))
            .cloned()
            .collect())
    }

    async fn get_teams_by_status(&self, status: TeamStatus) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.status == status)
            .cloned()
            .collect())
    }

    async fn get_teams_by_captain(&self, captain_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.captain_id == Some(captain_id))
            .cloned()
            .collect())
    }

    async fn search_teams(&self, query: String) -> Result<Vec<Team>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        Ok(self
            .teams
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.name.to_lowercase().contains(&query_lower))
            .cloned()
            .collect())
    }
    async fn add_player_to_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
        _role: TeamMemberRole,
        _position: Option<String>,
    ) -> Result<TeamMember, DatabaseError> {
        Err(DatabaseError::NotFound(
            "mock: effectif non géré".to_string(),
        ))
    }

    async fn remove_player_from_team(
        &self,
        _team_id: Uuid,
        _player_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        Ok(false)
    }

    async fn get_team_members(
        &self,
        _team_id: Uuid,
    ) -> Result<Vec<TeamMemberWithPlayer>, DatabaseError> {
        Ok(Vec::new())
    }

    async fn get_teams_of_player(&self, _player_id: Uuid) -> Result<Vec<Team>, DatabaseError> {
        // ce mock interne ne gère pas les effectifs : aucune équipe
        Ok(Vec::new())
    }
}
