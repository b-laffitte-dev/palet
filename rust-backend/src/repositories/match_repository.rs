//! Match Repository - Database operations for matches
//!
//! This module provides the database operations for managing Palet Vendéen matches.
//! It implements the TDD harness requirements for match functionality.

use async_trait::async_trait;
use palet_shared::{
    CreateMatchRequest, MancheScore, Match, MatchStatus, MatchWinner, UpdateMatchRequest,
};
use serde_json;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::db::DatabaseError;
use crate::repositories::enum_conv::{enum_from_db_string, enum_to_db_string};

// ============================================
// MATCH REPOSITORY TRAIT (Interface)
// ============================================

/// Trait defining the interface for match repository operations
#[async_trait]
pub trait MatchRepository {
    // CRUD Operations
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, DatabaseError>;
    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, DatabaseError>;
    async fn get_matches(&self) -> Result<Vec<Match>, DatabaseError>;
    async fn get_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError>;
    async fn get_matches_by_tournament(
        &self,
        tournament_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError>;
    async fn get_matches_by_status(&self, status: MatchStatus)
        -> Result<Vec<Match>, DatabaseError>;
    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, DatabaseError>;
    async fn delete_match(&self, match_id: Uuid) -> Result<bool, DatabaseError>;

    // Match Lifecycle Operations
    async fn start_match(&self, match_id: Uuid) -> Result<Match, DatabaseError>;
    async fn complete_match(
        &self,
        match_id: Uuid,
        winner: MatchWinner,
    ) -> Result<Match, DatabaseError>;

    // Manche Operations (Palet Vendéen specific)
    async fn add_manche(&self, match_id: Uuid, manche: MancheScore)
        -> Result<Match, DatabaseError>;

    // Verification Operations
    async fn verify_match(&self, match_id: Uuid, verifier_id: Uuid)
        -> Result<Match, DatabaseError>;
    async fn unverify_match(&self, match_id: Uuid) -> Result<Match, DatabaseError>;

    // Query Operations
    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, DatabaseError>;

    // Championship-specific operations
}

// ============================================
// POSTGRES MATCH REPOSITORY (Implementation)
// ============================================

/// PostgreSQL implementation of MatchRepository
#[derive(Clone)]
pub struct PostgresMatchRepository {
    pool: Arc<PgPool>,
}

impl PostgresMatchRepository {
    /// Create a new PostgresMatchRepository
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    // Helper function to convert database row to Match
    async fn row_to_match(row: sqlx::postgres::PgRow) -> Result<Match, sqlx::Error> {
        let id: Uuid = row.get("id");
        let championship_id: Option<Uuid> = row.get("championship_id");
        let tournament_id: Option<Uuid> = row.get("tournament_id");
        let journee: Option<i32> = row.get("journee");
        let phase: Option<String> = row.get("phase");
        let round: Option<String> = row.get("round");
        let team1_id: Uuid = row.get("team1_id");
        let team2_id: Uuid = row.get("team2_id");
        let team1_score: Option<i32> = row.get("team1_score");
        let team2_score: Option<i32> = row.get("team2_score");
        let winner_str: Option<String> = row.get("winner");
        let winner: Option<MatchWinner> = winner_str
            .as_deref()
            .and_then(|s| enum_from_db_string(s).ok());
        let manches_json: Option<serde_json::Value> = row.get("manches");
        let manches: Option<Vec<MancheScore>> =
            manches_json.and_then(|v| serde_json::from_value(v).ok());
        let best_of: Option<i32> = row.get("best_of");
        let current_manche: Option<i32> = row.get("current_manche");
        let current_scores = row.get("current_scores");
        let current_scores: Option<palet_shared::CurrentScores> = match current_scores {
            Some(value) => serde_json::from_value(value).ok(),
            None => None,
        };
        let status_str: String = row.get("status");
        let status: MatchStatus =
            enum_from_db_string(&status_str).unwrap_or(MatchStatus::Scheduled);
        let verified: bool = row.get("verified");
        let verified_by: Option<Uuid> = row.get("verified_by");
        let verified_at: Option<time::OffsetDateTime> = row.get("verified_at");
        let date: time::OffsetDateTime = row.get("date");
        let time: Option<String> = row.get("time");
        let location: Option<String> = row.get("location");
        let duration: Option<String> = row.get("duration");
        let created_at: time::OffsetDateTime = row.get("created_at");
        let updated_at: time::OffsetDateTime = row.get("updated_at");
        let started_at: Option<time::OffsetDateTime> = row.get("started_at");
        let ended_at: Option<time::OffsetDateTime> = row.get("ended_at");

        Ok(Match {
            id,
            championship_id,
            tournament_id,
            journee,
            phase,
            round,
            team1_id,
            team2_id,
            team1_score,
            team2_score,
            winner,
            manches,
            best_of,
            current_manche,
            current_scores,
            status,
            verified,
            verified_by,
            verified_at,
            date,
            time,
            location,
            duration,
            created_at,
            updated_at,
            started_at,
            ended_at,
        })
    }
}

#[async_trait]
impl MatchRepository for PostgresMatchRepository {
    async fn create_match(&self, request: CreateMatchRequest) -> Result<Match, DatabaseError> {
        let match_obj = Match {
            id: Uuid::new_v4(),
            championship_id: request.championship_id,
            tournament_id: request.tournament_id,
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

        // Insert into database
        let query = r#"
            INSERT INTO matches (
                id, championship_id, tournament_id, journee, phase, round,
                team1_id, team2_id, team1_score, team2_score, winner,
                manches, best_of, current_manche, current_scores, status,
                verified, verified_by, verified_at, date, time, location,
                duration, created_at, updated_at, started_at, ended_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6,
                $7, $8, $9, $10, $11,
                $12, $13, $14, $15, $16,
                $17, $18, $19, $20, $21, $22,
                $23, $24, $25, $26, $27
            )
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_obj.id)
            .bind(match_obj.championship_id)
            .bind(match_obj.tournament_id)
            .bind(match_obj.journee)
            .bind(match_obj.phase)
            .bind(match_obj.round)
            .bind(match_obj.team1_id)
            .bind(match_obj.team2_id)
            .bind(match_obj.team1_score)
            .bind(match_obj.team2_score)
            .bind(enum_to_db_string(&match_obj.winner))
            .bind(sqlx::types::Json(&match_obj.manches))
            .bind(match_obj.best_of)
            .bind(match_obj.current_manche)
            .bind(sqlx::types::Json(match_obj.current_scores))
            .bind(enum_to_db_string(&match_obj.status))
            .bind(match_obj.verified)
            .bind(match_obj.verified_by)
            .bind(match_obj.verified_at)
            .bind(match_obj.date)
            .bind(match_obj.time)
            .bind(match_obj.location)
            .bind(match_obj.duration)
            .bind(match_obj.created_at)
            .bind(match_obj.updated_at)
            .bind(match_obj.started_at)
            .bind(match_obj.ended_at)
            .fetch_one(&*self.pool)
            .await?;

        Self::row_to_match(row).await.map_err(DatabaseError::from)
    }

    async fn get_match(&self, match_id: Uuid) -> Result<Option<Match>, DatabaseError> {
        let query = "SELECT * FROM matches WHERE id = $1";
        let row = sqlx::query(query)
            .bind(match_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Ok(Some(Self::row_to_match(row).await?)),
            None => Ok(None),
        }
    }

    async fn get_matches(&self) -> Result<Vec<Match>, DatabaseError> {
        let query = "SELECT * FROM matches ORDER BY created_at DESC";
        let rows = sqlx::query(query).fetch_all(&*self.pool).await?;

        let mut matches = Vec::new();
        for row in rows {
            matches.push(Self::row_to_match(row).await?);
        }
        Ok(matches)
    }

    async fn get_matches_by_championship(
        &self,
        championship_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        let query = "SELECT * FROM matches WHERE championship_id = $1 ORDER BY date, journee";
        let rows = sqlx::query(query)
            .bind(championship_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut matches = Vec::new();
        for row in rows {
            matches.push(Self::row_to_match(row).await?);
        }
        Ok(matches)
    }

    async fn get_matches_by_tournament(
        &self,
        tournament_id: Uuid,
    ) -> Result<Vec<Match>, DatabaseError> {
        let query = "SELECT * FROM matches WHERE tournament_id = $1 ORDER BY date, journee";
        let rows = sqlx::query(query)
            .bind(tournament_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut matches = Vec::new();
        for row in rows {
            matches.push(Self::row_to_match(row).await?);
        }
        Ok(matches)
    }

    async fn get_matches_by_status(
        &self,
        status: MatchStatus,
    ) -> Result<Vec<Match>, DatabaseError> {
        let query = "SELECT * FROM matches WHERE status = $1 ORDER BY date";
        let rows = sqlx::query(query)
            .bind(enum_to_db_string(&status))
            .fetch_all(&*self.pool)
            .await?;

        let mut matches = Vec::new();
        for row in rows {
            matches.push(Self::row_to_match(row).await?);
        }
        Ok(matches)
    }

    async fn update_match(
        &self,
        match_id: Uuid,
        request: UpdateMatchRequest,
    ) -> Result<Option<Match>, DatabaseError> {
        // Check if match exists
        let Some(mut match_obj) = self.get_match(match_id).await? else {
            return Ok(None);
        };

        // Update fields from request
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

        // Update in database
        let query = r#"
            UPDATE matches SET
                team1_score = COALESCE($1, team1_score),
                team2_score = COALESCE($2, team2_score),
                winner = COALESCE($3, winner),
                status = COALESCE($4, status),
                verified = COALESCE($5, verified),
                updated_at = $6
            WHERE id = $7
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_obj.team1_score)
            .bind(match_obj.team2_score)
            .bind(enum_to_db_string(&match_obj.winner))
            .bind(enum_to_db_string(&match_obj.status))
            .bind(match_obj.verified)
            .bind(match_obj.updated_at)
            .bind(match_id)
            .fetch_one(&*self.pool)
            .await?;

        Ok(Some(Self::row_to_match(row).await?))
    }

    async fn delete_match(&self, match_id: Uuid) -> Result<bool, DatabaseError> {
        let query = "DELETE FROM matches WHERE id = $1";
        let result = sqlx::query(query)
            .bind(match_id)
            .execute(&*self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn start_match(&self, match_id: Uuid) -> Result<Match, DatabaseError> {
        let query = r#"
            UPDATE matches SET
                status = 'in_progress',
                started_at = NOW(),
                updated_at = NOW()
            WHERE id = $1 AND status = 'scheduled'
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Self::row_to_match(row).await.map_err(DatabaseError::from),
            None => Err(DatabaseError::ValidationError(
                "Seul un match programmé peut être démarré (ou match introuvable)".to_string(),
            )),
        }
    }

    async fn complete_match(
        &self,
        match_id: Uuid,
        winner: MatchWinner,
    ) -> Result<Match, DatabaseError> {
        let query = r#"
            UPDATE matches SET
                status = 'completed',
                winner = $2,
                ended_at = NOW(),
                updated_at = NOW()
            WHERE id = $1 AND status = 'in_progress'
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_id)
            .bind(enum_to_db_string(&winner))
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Self::row_to_match(row).await.map_err(DatabaseError::from),
            None => Err(DatabaseError::ValidationError(
                "Seul un match en cours peut être terminé (ou match introuvable)".to_string(),
            )),
        }
    }

    async fn add_manche(
        &self,
        match_id: Uuid,
        manche: MancheScore,
    ) -> Result<Match, DatabaseError> {
        // Get current match
        let match_obj = self.get_match(match_id).await?.ok_or_else(|| {
            DatabaseError::NotFound(format!("Match with id {} not found", match_id))
        })?;

        // Initialize manches if None
        let mut manches = match_obj.manches.clone().unwrap_or_default();

        // Check if manche number already exists
        let current_manche = manche.number;
        if let Some(existing) = manches.iter_mut().find(|m| m.number == manche.number) {
            *existing = manche;
        } else {
            manches.push(manche);
        }
        manches.sort_by_key(|m| m.number);

        // Calculate current scores
        let team1_total: i32 = manches.iter().map(|m| m.team1).sum();
        let team2_total: i32 = manches.iter().map(|m| m.team2).sum();
        let current_scores = palet_shared::CurrentScores {
            team1: team1_total,
            team2: team2_total,
            manche: current_manche,
        };

        // Update match
        let query = r#"
            UPDATE matches SET
                manches = $2,
                current_manche = $3,
                current_scores = $4,
                team1_score = $5,
                team2_score = $6,
                updated_at = NOW()
            WHERE id = $1 AND status = 'in_progress'
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_id)
            .bind(sqlx::types::Json(manches))
            .bind(Some(current_manche))
            .bind(sqlx::types::Json(Some(current_scores)))
            .bind(Some(team1_total))
            .bind(Some(team2_total))
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Self::row_to_match(row).await.map_err(DatabaseError::from),
            None => Err(DatabaseError::ValidationError(
                "Manche impossible hors match en cours".to_string(),
            )),
        }
    }

    async fn verify_match(
        &self,
        match_id: Uuid,
        verifier_id: Uuid,
    ) -> Result<Match, DatabaseError> {
        let query = r#"
            UPDATE matches SET
                verified = true,
                verified_by = $2,
                verified_at = NOW(),
                updated_at = NOW()
            WHERE id = $1 AND status = 'completed'
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_id)
            .bind(verifier_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Self::row_to_match(row).await.map_err(DatabaseError::from),
            None => Err(DatabaseError::ValidationError(
                "Seul un match terminé peut être vérifié (ou match introuvable)".to_string(),
            )),
        }
    }

    async fn unverify_match(&self, match_id: Uuid) -> Result<Match, DatabaseError> {
        let query = r#"
            UPDATE matches SET
                verified = false,
                verified_by = NULL,
                verified_at = NULL,
                updated_at = NOW()
            WHERE id = $1 AND verified = true
            RETURNING *
        "#;

        let row = sqlx::query(query)
            .bind(match_id)
            .fetch_optional(&*self.pool)
            .await?;

        match row {
            Some(row) => Self::row_to_match(row).await.map_err(DatabaseError::from),
            None => Err(DatabaseError::ValidationError(
                "Seul un match vérifié peut être dé-vérifié (ou match introuvable)".to_string(),
            )),
        }
    }

    async fn get_matches_by_team(&self, team_id: Uuid) -> Result<Vec<Match>, DatabaseError> {
        let query = r#"
            SELECT * FROM matches 
            WHERE team1_id = $1 OR team2_id = $1 
            ORDER BY date DESC
        "#;
        let rows = sqlx::query(query)
            .bind(team_id)
            .fetch_all(&*self.pool)
            .await?;

        let mut matches = Vec::new();
        for row in rows {
            matches.push(Self::row_to_match(row).await?);
        }
        Ok(matches)
    }
}
