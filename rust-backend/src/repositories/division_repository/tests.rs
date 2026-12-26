use super::*;
use std::sync::Mutex;

/// In-memory mock mirroring the Postgres rules: validation, uniqueness per
/// (league_id, season, name), auto-incremented position, ordered listing.
struct MockDivisionRepository {
    divisions: Mutex<Vec<Division>>,
}

impl MockDivisionRepository {
    fn new() -> Self {
        Self {
            divisions: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl DivisionRepository for MockDivisionRepository {
    async fn create_division(
        &self,
        request: CreateDivisionRequest,
    ) -> Result<Division, DatabaseError> {
        let (name, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let league_id = request.league_id;

        let mut divisions = self.divisions.lock().unwrap();
        if divisions
            .iter()
            .any(|d| d.league_id == league_id && d.season == season && d.name == name)
        {
            return Err(DatabaseError::ValidationError(format!(
                "La division {name} existe déjà pour cette ligue (saison {season})"
            )));
        }

        let position = divisions
            .iter()
            .filter(|d| d.league_id == league_id && d.season == season)
            .map(|d| d.position)
            .max()
            .unwrap_or(0)
            + 1;
        let now = OffsetDateTime::now_utc();
        let division = Division {
            id: Uuid::new_v4(),
            name,
            league_id,
            season,
            position,
            created_at: now,
            updated_at: now,
        };
        divisions.push(division.clone());
        Ok(division)
    }

    async fn get_division(&self, id: Uuid) -> Result<Option<Division>, DatabaseError> {
        Ok(self
            .divisions
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.id == id)
            .cloned())
    }

    async fn get_divisions(&self, league_id: Option<Uuid>) -> Result<Vec<Division>, DatabaseError> {
        let mut divisions = self.divisions.lock().unwrap().clone();
        if let Some(league_id) = &league_id {
            divisions.retain(|d| &d.league_id == league_id);
        }
        divisions.sort_by(|a, b| {
            a.league_id
                .cmp(&b.league_id)
                .then(a.position.cmp(&b.position))
                .then(a.name.cmp(&b.name))
        });
        Ok(divisions)
    }

    async fn update_division(
        &self,
        id: Uuid,
        request: UpdateDivisionRequest,
    ) -> Result<Option<Division>, DatabaseError> {
        let (name, league_id, season) = request
            .validated()
            .map_err(DatabaseError::ValidationError)?;
        let mut divisions = self.divisions.lock().unwrap();
        let Some(division) = divisions.iter_mut().find(|d| d.id == id) else {
            return Ok(None);
        };
        if let Some(n) = name {
            division.name = n;
        }
        if let Some(l) = league_id {
            division.league_id = l;
        }
        if let Some(s) = season {
            division.season = s;
        }
        division.updated_at = OffsetDateTime::now_utc();
        Ok(Some(division.clone()))
    }

    async fn delete_division(&self, id: Uuid) -> Result<bool, DatabaseError> {
        let mut divisions = self.divisions.lock().unwrap();
        let before = divisions.len();
        divisions.retain(|d| d.id != id);
        Ok(divisions.len() != before)
    }
}

/// Ligue de test principale (remplace l'ancien texte « Deux-Sèvres »).
fn league_a() -> Uuid {
    Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("uuid valide")
}

/// Autre ligue de test (remplace l'ancien texte « Vendée »).
fn league_b() -> Uuid {
    Uuid::parse_str("22222222-2222-2222-2222-222222222222").expect("uuid valide")
}

fn request(name: &str) -> CreateDivisionRequest {
    CreateDivisionRequest {
        name: name.to_string(),
        league_id: league_a(),
        season: "2026-2027".to_string(),
    }
}

#[tokio::test]
async fn update_division_applies_partial_changes_and_reports_missing() {
    let repo = MockDivisionRepository::new();
    let d1 = repo.create_division(request("D1")).await.expect("d1");

    let updated = repo
        .update_division(
            d1.id,
            UpdateDivisionRequest {
                name: Some(" d5 ".to_string()),
                league_id: None,
                season: None,
            },
        )
        .await
        .expect("update")
        .expect("précédemment créé");
    assert_eq!(updated.name, "D5");
    assert_eq!(updated.league_id, league_a());

    let missing = repo
        .update_division(
            Uuid::new_v4(),
            UpdateDivisionRequest {
                name: Some("D9".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("pas d'erreur");
    assert!(missing.is_none());
}

#[tokio::test]
async fn create_assigns_increasing_positions_per_league_and_season() {
    let repo = MockDivisionRepository::new();

    let d1 = repo.create_division(request("D1")).await.expect("d1");
    let d2 = repo.create_division(request("d2")).await.expect("d2");
    assert_eq!(d1.position, 1);
    assert_eq!(d2.position, 2);
    assert_eq!(d2.name, "D2");

    // Another season restarts at position 1.
    let mut other_season = request("D1");
    other_season.season = "2027-2028".to_string();
    let d1_next = repo.create_division(other_season).await.expect("d1 next");
    assert_eq!(d1_next.position, 1);

    // Another league restarts at position 1 too.
    let mut other_league = request("D1");
    other_league.league_id = league_b();
    let d1_other = repo.create_division(other_league).await.expect("d1 other");
    assert_eq!(d1_other.position, 1);
}

#[tokio::test]
async fn create_rejects_duplicate_name_for_same_league_and_season() {
    let repo = MockDivisionRepository::new();
    repo.create_division(request("D1")).await.expect("d1");

    let err = repo.create_division(request("D1")).await.unwrap_err();

    assert!(matches!(err, DatabaseError::ValidationError(_)));

    // Le même nom est accepté dans une autre ligue.
    let mut other_league = request("D1");
    other_league.league_id = league_b();
    repo.create_division(other_league)
        .await
        .expect("autre ligue");
}

#[tokio::test]
async fn create_rejects_invalid_name() {
    let repo = MockDivisionRepository::new();

    let err = repo.create_division(request("  ")).await.unwrap_err();

    assert!(matches!(err, DatabaseError::ValidationError(_)));
}

#[tokio::test]
async fn get_divisions_filters_by_league_and_orders_by_position() {
    let repo = MockDivisionRepository::new();
    // Created D2 first on purpose: listing follows creation order
    // (position), not alphabetical order.
    repo.create_division(request("D2")).await.expect("d2");
    repo.create_division(request("D1")).await.expect("d1");
    let mut other_league = request("D1");
    other_league.league_id = league_b();
    repo.create_division(other_league).await.expect("b d1");

    let league_a_divisions = repo.get_divisions(Some(league_a())).await.expect("list");

    let names: Vec<&str> = league_a_divisions.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, vec!["D2", "D1"]);
}

#[tokio::test]
async fn delete_removes_division_and_reports_missing() {
    let repo = MockDivisionRepository::new();
    let d1 = repo.create_division(request("D1")).await.expect("d1");

    assert!(repo.delete_division(d1.id).await.expect("delete"));
    assert!(!repo.delete_division(d1.id).await.expect("delete again"));
    assert!(repo
        .get_divisions(Some(league_a()))
        .await
        .expect("list")
        .is_empty());
}
