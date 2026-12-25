//! Mock de `ClubRepository` pour les tests unitaires.
//!
//! Sorti du repository de production : compilé uniquement via
//! `#[cfg(test)] pub mod test_mocks;` dans `repositories/mod.rs`.

use async_trait::async_trait;
use palet_shared::{
    Club, ClubDivision, ClubStatus, CreateClubRequest, Division, UpdateClubRequest,
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::club_repository::ClubRepository;

/// Mock implementation of ClubRepository for testing
#[derive(Clone, Default)]
pub struct MockClubRepository {
    pub clubs: std::sync::Arc<std::sync::Mutex<Vec<Club>>>,
    pub should_fail: bool,
}

impl MockClubRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_clubs(clubs: Vec<Club>) -> Self {
        Self {
            clubs: std::sync::Arc::new(std::sync::Mutex::new(clubs)),
            should_fail: false,
        }
    }

    pub fn set_fail(&mut self, fail: bool) {
        self.should_fail = fail;
    }

    pub fn add_club(&mut self, club: Club) {
        self.clubs.lock().unwrap().push(club);
    }
}

#[async_trait]
impl ClubRepository for MockClubRepository {
    async fn create_club(&self, request: CreateClubRequest) -> Result<Club, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let club = Club {
            id: Uuid::new_v4(),
            name: request.name,
            nickname: request.nickname,
            code: request.code,
            logo: None,
            address: None,
            city: request.city,
            postal_code: request.postal_code,
            league: request.league,
            divisions: Vec::new(),
            federation_id: Some(request.federation_id),
            status: ClubStatus::Active,
            players_count: 0,
            teams_count: 0,
            contact_email: request.contact_email,
            contact_phone: request.contact_phone,
            website: request.website,
            social: palet_shared::SocialLinks {
                facebook: None,
                twitter: None,
                instagram: None,
            },
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        };

        Ok(club)
    }

    async fn get_club(&self, club_id: Uuid) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .cloned())
    }

    async fn get_clubs(&self) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.clubs.lock().unwrap().clone())
    }

    async fn update_club(
        &self,
        club_id: Uuid,
        request: UpdateClubRequest,
    ) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let mut clubs = self.clubs.lock().unwrap();
        if let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) {
            if let Some(name) = request.name {
                club.name = name;
            }
            if let Some(nickname) = request.nickname {
                club.nickname = Some(nickname);
            }
            if let Some(code) = request.code {
                club.code = code;
            }
            if let Some(city) = request.city {
                club.city = city;
            }
            if let Some(postal_code) = request.postal_code {
                club.postal_code = Some(postal_code);
            }
            if let Some(league) = request.league {
                club.league = league;
            }
            if let Some(federation_id) = request.federation_id {
                club.federation_id = federation_id;
            }
            if let Some(contact_email) = request.contact_email {
                club.contact_email = Some(contact_email);
            }
            if let Some(contact_phone) = request.contact_phone {
                club.contact_phone = Some(contact_phone);
            }
            if let Some(website) = request.website {
                club.website = Some(website);
            }

            club.updated_at = OffsetDateTime::now_utc();

            Ok(Some(club.clone()))
        } else {
            Ok(None)
        }
    }

    async fn delete_club(&self, club_id: Uuid) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let index = self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .position(|c| c.id == club_id);
        Ok(index.is_some())
    }

    async fn get_clubs_by_league(&self, league: String) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.league == league)
            .cloned()
            .collect())
    }

    async fn get_clubs_by_division(&self, division_id: Uuid) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.divisions.iter().any(|d| d.id == division_id))
            .cloned()
            .collect())
    }

    async fn get_clubs_by_status(&self, status: ClubStatus) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.status == status)
            .cloned()
            .collect())
    }

    async fn get_clubs_by_federation(
        &self,
        _federation_id: Uuid,
    ) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self.clubs.lock().unwrap().clone())
    }

    async fn get_club_by_code(&self, code: &str) -> Result<Option<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.code == code)
            .cloned())
    }

    async fn search_clubs(&self, query: String) -> Result<Vec<Club>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .filter(|c| {
                c.name.to_lowercase().contains(&query_lower)
                    || c.code.to_lowercase().contains(&query_lower)
                    || c.city.to_lowercase().contains(&query_lower)
            })
            .cloned()
            .collect())
    }

    async fn get_club_divisions(&self, club_id: Uuid) -> Result<Vec<Division>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .map(|c| c.divisions.clone())
            .unwrap_or_default())
    }

    async fn add_division_to_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        let mut clubs = self.clubs.lock().unwrap();
        let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) else {
            return Err(DatabaseError::NotFound(format!(
                "Club introuvable : {club_id}"
            )));
        };
        if club.divisions.iter().any(|d| d.id == division_id) {
            return Ok(false);
        }
        club.divisions.push(Division {
            id: division_id,
            name: format!("D-{division_id}"),
            league: club.league.clone(),
            season: "2026-2027".to_string(),
            position: club.divisions.len() as i32 + 1,
            created_at: OffsetDateTime::now_utc(),
            updated_at: OffsetDateTime::now_utc(),
        });
        Ok(true)
    }

    async fn remove_division_from_club(
        &self,
        club_id: Uuid,
        division_id: Uuid,
    ) -> Result<bool, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        let mut clubs = self.clubs.lock().unwrap();
        let Some(club) = clubs.iter_mut().find(|c| c.id == club_id) else {
            return Ok(false);
        };
        let before = club.divisions.len();
        club.divisions.retain(|d| d.id != division_id);
        Ok(club.divisions.len() != before)
    }

    async fn get_club_division_assignments(
        &self,
        club_id: Uuid,
    ) -> Result<Vec<ClubDivision>, DatabaseError> {
        if self.should_fail {
            return Err(DatabaseError::ConnectionError(
                "Mock connection failed".to_string(),
            ));
        }
        Ok(self
            .clubs
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == club_id)
            .map(|c| {
                c.divisions
                    .iter()
                    .map(|d| ClubDivision {
                        club_id,
                        division: d.clone(),
                        created_at: OffsetDateTime::now_utc(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}
