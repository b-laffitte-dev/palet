//! Repository des feuilles de match (Feuille de Match CDSMR 79).
//!
//! Une feuille de match est rattachée à un match (relation 1:1) et contient
//! l'en-tête (championnat, division, date, horaires), la composition des
//! équipes (P-1 à P-6 par club), les scores et les signatures.

use async_trait::async_trait;
use palet_shared::{MatchSheet, MatchSheetPlayer, UpsertMatchSheetRequest};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use uuid::Uuid;

use crate::db::DatabaseError;

#[async_trait]
pub trait MatchSheetRepository {
    /// Récupère la feuille de match d'un match (ou None si absente).
    async fn get_by_match_id(&self, match_id: Uuid) -> Result<Option<MatchSheet>, DatabaseError>;

    /// Récupère une feuille de match par son identifiant.
    async fn get_by_id(&self, id: Uuid) -> Result<Option<MatchSheet>, DatabaseError>;

    /// Crée ou met à jour la feuille de match d'un match (upsert).
    async fn upsert(
        &self,
        match_id: Uuid,
        request: UpsertMatchSheetRequest,
    ) -> Result<MatchSheet, DatabaseError>;

    /// Supprime la feuille de match d'un match.
    async fn delete_by_match_id(&self, match_id: Uuid) -> Result<bool, DatabaseError>;
}

pub struct PostgresMatchSheetRepository {
    pool: Arc<PgPool>,
}

impl PostgresMatchSheetRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    fn row_to_match_sheet(row: sqlx::postgres::PgRow) -> Result<MatchSheet, DatabaseError> {
        let joueurs_a_json: serde_json::Value = row.get("joueurs_a");
        let joueurs_b_json: serde_json::Value = row.get("joueurs_b");
        let joueurs_a: Vec<MatchSheetPlayer> = serde_json::from_value(joueurs_a_json)
            .map_err(|e| DatabaseError::QueryError(format!("joueurs_a invalide: {e}")))?;
        let joueurs_b: Vec<MatchSheetPlayer> = serde_json::from_value(joueurs_b_json)
            .map_err(|e| DatabaseError::QueryError(format!("joueurs_b invalide: {e}")))?;

        Ok(MatchSheet {
            id: row.get("id"),
            match_id: row.get("match_id"),
            championnat: row.get("championnat"),
            division: row.get("division"),
            date: row.get("date"),
            journee: row.get("journee"),
            heure_debut: row.get("heure_debut"),
            heure_fin: row.get("heure_fin"),
            temps_match: row.get("temps_match"),
            lieu: row.get("lieu"),
            club_a_id: row.get("club_a_id"),
            club_b_id: row.get("club_b_id"),
            nom_responsable_a: row.get("nom_responsable_a"),
            nom_responsable_b: row.get("nom_responsable_b"),
            joueurs_a,
            joueurs_b,
            score_a: row.get("score_a"),
            score_b: row.get("score_b"),
            plaque: row.get("plaque"),
            exempts_a: row.get("exempts_a"),
            exempts_b: row.get("exempts_b"),
            remarques: row.get("remarques"),
            signature_a: row.get("signature_a"),
            signature_b: row.get("signature_b"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }
}

#[async_trait]
impl MatchSheetRepository for PostgresMatchSheetRepository {
    async fn get_by_match_id(&self, match_id: Uuid) -> Result<Option<MatchSheet>, DatabaseError> {
        let row = sqlx::query(
            r#"
            SELECT id, match_id, championnat, division, date, journee,
                   heure_debut, heure_fin, temps_match, lieu,
                   club_a_id, club_b_id, nom_responsable_a, nom_responsable_b,
                   joueurs_a, joueurs_b,
                   score_a, score_b, plaque, exempts_a, exempts_b,
                   remarques, signature_a, signature_b,
                   created_at, updated_at
            FROM match_sheets
            WHERE match_id = $1
            "#,
        )
        .bind(match_id)
        .fetch_optional(&*self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(Self::row_to_match_sheet(r)?)),
            None => Ok(None),
        }
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Option<MatchSheet>, DatabaseError> {
        let row = sqlx::query(
            r#"
            SELECT id, match_id, championnat, division, date, journee,
                   heure_debut, heure_fin, temps_match, lieu,
                   club_a_id, club_b_id, nom_responsable_a, nom_responsable_b,
                   joueurs_a, joueurs_b,
                   score_a, score_b, plaque, exempts_a, exempts_b,
                   remarques, signature_a, signature_b,
                   created_at, updated_at
            FROM match_sheets
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&*self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(Self::row_to_match_sheet(r)?)),
            None => Ok(None),
        }
    }

    async fn upsert(
        &self,
        match_id: Uuid,
        request: UpsertMatchSheetRequest,
    ) -> Result<MatchSheet, DatabaseError> {
        let joueurs_a_json = serde_json::to_value(&request.joueurs_a)
            .map_err(|e| DatabaseError::QueryError(format!("joueurs_a invalide: {e}")))?;
        let joueurs_b_json = serde_json::to_value(&request.joueurs_b)
            .map_err(|e| DatabaseError::QueryError(format!("joueurs_b invalide: {e}")))?;

        let row = sqlx::query(
            r#"
            INSERT INTO match_sheets (
                match_id, championnat, division, date, journee,
                heure_debut, heure_fin, temps_match, lieu,
                club_a_id, club_b_id, nom_responsable_a, nom_responsable_b,
                joueurs_a, joueurs_b,
                score_a, score_b, plaque, exempts_a, exempts_b,
                remarques, signature_a, signature_b, updated_at
            )
            VALUES (
                $1, $2, $3, $4, $5,
                $6, $7, $8, $9,
                $10, $11, $12, $13,
                $14, $15,
                $16, $17, $18, $19, $20,
                $21, $22, $23, NOW()
            )
            ON CONFLICT (match_id) DO UPDATE SET
                championnat = EXCLUDED.championnat,
                division = EXCLUDED.division,
                date = EXCLUDED.date,
                journee = EXCLUDED.journee,
                heure_debut = EXCLUDED.heure_debut,
                heure_fin = EXCLUDED.heure_fin,
                temps_match = EXCLUDED.temps_match,
                lieu = EXCLUDED.lieu,
                club_a_id = EXCLUDED.club_a_id,
                club_b_id = EXCLUDED.club_b_id,
                nom_responsable_a = EXCLUDED.nom_responsable_a,
                nom_responsable_b = EXCLUDED.nom_responsable_b,
                joueurs_a = EXCLUDED.joueurs_a,
                joueurs_b = EXCLUDED.joueurs_b,
                score_a = EXCLUDED.score_a,
                score_b = EXCLUDED.score_b,
                plaque = EXCLUDED.plaque,
                exempts_a = EXCLUDED.exempts_a,
                exempts_b = EXCLUDED.exempts_b,
                remarques = EXCLUDED.remarques,
                signature_a = EXCLUDED.signature_a,
                signature_b = EXCLUDED.signature_b,
                updated_at = NOW()
            RETURNING id, match_id, championnat, division, date, journee,
                      heure_debut, heure_fin, temps_match, lieu,
                      club_a_id, club_b_id, nom_responsable_a, nom_responsable_b,
                      joueurs_a, joueurs_b,
                      score_a, score_b, plaque, exempts_a, exempts_b,
                      remarques, signature_a, signature_b,
                      created_at, updated_at
            "#,
        )
        .bind(match_id)
        .bind(&request.championnat)
        .bind(&request.division)
        .bind(request.date)
        .bind(request.journee)
        .bind(&request.heure_debut)
        .bind(&request.heure_fin)
        .bind(&request.temps_match)
        .bind(&request.lieu)
        .bind(request.club_a_id)
        .bind(request.club_b_id)
        .bind(&request.nom_responsable_a)
        .bind(&request.nom_responsable_b)
        .bind(joueurs_a_json)
        .bind(joueurs_b_json)
        .bind(request.score_a)
        .bind(request.score_b)
        .bind(&request.plaque)
        .bind(request.exempts_a)
        .bind(request.exempts_b)
        .bind(&request.remarques)
        .bind(&request.signature_a)
        .bind(&request.signature_b)
        .fetch_one(&*self.pool)
        .await?;

        Self::row_to_match_sheet(row)
    }

    async fn delete_by_match_id(&self, match_id: Uuid) -> Result<bool, DatabaseError> {
        let result = sqlx::query("DELETE FROM match_sheets WHERE match_id = $1")
            .bind(match_id)
            .execute(&*self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
