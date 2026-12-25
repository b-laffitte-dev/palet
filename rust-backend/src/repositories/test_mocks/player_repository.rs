//! Mock de `PlayerRepository` pour les tests unitaires.
//!
//! Sorti du repository de production : compilé uniquement via
//! `#[cfg(test)] pub mod test_mocks;` dans `repositories/mod.rs`.

use async_trait::async_trait;
use palet_shared::{CreatePlayerRequest, LicenseStatus, Player, PlayerStatus};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::player_repository::PlayerRepository;

/// Mock implementation of PlayerRepository for testing
#[derive(Clone, Default)]
pub struct MockPlayerRepository {
    pub players: std::sync::Arc<std::sync::Mutex<Vec<Player>>>,
    pub should_fail: bool,
}

impl MockPlayerRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_players(players: Vec<Player>) -> Self {
        Self {
            players: std::sync::Arc::new(std::sync::Mutex::new(players)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_player(&mut self, player: Player) {
        self.players.lock().unwrap().push(player);
    }
}

#[async_trait]
impl PlayerRepository for MockPlayerRepository {
    async fn create_player(&self, request: CreatePlayerRequest) -> Result<Player, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let age: i32 = ((OffsetDateTime::now_utc() - request.birth_date).whole_days() / 365) as i32;

        let player = Player {
            id: Uuid::new_v4(),
            first_name: request.first_name.clone(),
            last_name: request.last_name.clone(),
            full_name: format!("{} {}", request.first_name, request.last_name),
            alias: None,
            email: request.email,
            photo: None,
            status: PlayerStatus::Active,
            birth_date: request.birth_date,
            age,
            birth_place: None,
            nationality: request.nationality,
            dominant_hand: request.dominant_hand,
            play_style: None,
            phone: None,
            address: None,
            city: None,
            postal_code: None,
            club_id: request.club_id,
            club_number: None,
            category: request.category,
            license_number: request.license_number.unwrap_or_default(),
            license_date: request.license_date.unwrap_or(OffsetDateTime::now_utc()),
            license_status: LicenseStatus::Valid,
            registration_date: OffsetDateTime::now_utc(),
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        Ok(player)
    }

    async fn get_player(&self, player_id: Uuid) -> Result<Option<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.id == player_id)
            .cloned())
    }

    async fn get_players(&self) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.players.lock().unwrap().clone())
    }

    async fn update_player(
        &self,
        player_id: Uuid,
        request: CreatePlayerRequest,
    ) -> Result<Option<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut players = self.players.lock().unwrap();
        if let Some(player) = players.iter_mut().find(|p| p.id == player_id) {
            player.first_name = request.first_name.clone();
            player.last_name = request.last_name.clone();
            player.full_name = format!("{} {}", player.first_name, player.last_name);
            player.email = request.email;
            player.nationality = request.nationality;
            player.dominant_hand = request.dominant_hand;
            player.category = request.category;
            player.club_id = request.club_id;

            if let Some(license_number) = request.license_number {
                player.license_number = license_number;
            }
            if let Some(license_date) = request.license_date {
                player.license_date = license_date;
            }

            player.updated_at = OffsetDateTime::now_utc();

            Ok(Some(player.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_player(&self, player_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .players
            .lock()
            .unwrap()
            .iter()
            .position(|p| p.id == player_id);
        Ok(index.is_some())
    }

    async fn get_players_by_club(&self, club_id: Uuid) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.club_id == club_id)
            .cloned()
            .collect())
    }

    async fn get_players_by_category(
        &self,
        category: String,
    ) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.category == category)
            .cloned()
            .collect())
    }

    async fn get_players_by_status(
        &self,
        status: PlayerStatus,
    ) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.status == status)
            .cloned()
            .collect())
    }

    async fn get_players_by_license_status(
        &self,
        status: LicenseStatus,
    ) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.license_status == status)
            .cloned()
            .collect())
    }

    async fn search_players(&self, query: String) -> Result<Vec<Player>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .filter(|p| {
                p.first_name.to_lowercase().contains(&query_lower)
                    || p.last_name.to_lowercase().contains(&query_lower)
                    || p.full_name.to_lowercase().contains(&query_lower)
                    || p.email.to_lowercase().contains(&query_lower)
            })
            .cloned()
            .collect())
    }

    async fn find_by_license(&self, license: &str) -> Result<Option<Player>, DatabaseError> {
        Ok(self
            .players
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.license_number == license)
            .cloned())
    }
}
