//! Statistiques (analytics) calculées à partir des matchs et des dispo.
//!
//! Fonctions pures sur des slices : testables sans base de données.
//! Les handlers (`stats_handler`) se chargent des requêtes SQL.

use palet_shared::{
    AvailabilityStatus, ClubStats, CompetitionStats, Match, MatchAvailability, MatchStatus,
    MatchWinner, PlayerStats,
};
use uuid::Uuid;

/// Vrai si le match concerne l'une des équipes données.
fn match_involves_team(m: &Match, team_ids: &[Uuid]) -> bool {
    team_ids.contains(&m.team1_id) || team_ids.contains(&m.team2_id)
}

/// Vrai si l'équipe donnée a gagné le match.
fn team_won(m: &Match, team_id: &Uuid) -> bool {
    match m.winner {
        Some(MatchWinner::Team1) => m.team1_id == *team_id,
        Some(MatchWinner::Team2) => m.team2_id == *team_id,
        _ => false,
    }
}

/// Score marqué par l'équipe donnée dans ce match.
fn team_points(m: &Match, team_id: &Uuid) -> i64 {
    if m.team1_id == *team_id {
        m.team1_score.unwrap_or(0) as i64
    } else {
        m.team2_score.unwrap_or(0) as i64
    }
}

/// Stats d'un joueur : matchs terminés de ses équipes + ses dispo déclarées.
pub fn compute_player_stats(
    player_id: Uuid,
    team_ids: &[Uuid],
    matches: &[Match],
    disponibilites: &[MatchAvailability],
) -> PlayerStats {
    let played: Vec<&Match> = matches
        .iter()
        .filter(|m| m.status == MatchStatus::Completed && match_involves_team(m, team_ids))
        .collect();

    let mut wins = 0i64;
    let mut losses = 0i64;
    let mut draws = 0i64;
    let mut points_for = 0i64;
    let mut points_against = 0i64;
    for m in &played {
        // côté du joueur = l'équipe qui le contient
        let my_team = if team_ids.contains(&m.team1_id) {
            m.team1_id
        } else {
            m.team2_id
        };
        let opp_points = if my_team == m.team1_id {
            m.team2_score.unwrap_or(0) as i64
        } else {
            m.team1_score.unwrap_or(0) as i64
        };
        points_for += team_points(m, &my_team);
        points_against += opp_points;
        if team_won(m, &my_team) {
            wins += 1;
        } else if m.winner == Some(MatchWinner::Draw) {
            draws += 1;
        } else {
            losses += 1;
        }
    }

    let n = played.len() as i64;
    let dispo_declarees = disponibilites.len() as i64;
    let dispo_ok = disponibilites
        .iter()
        .filter(|d| d.status == AvailabilityStatus::Disponible)
        .count() as i64;

    PlayerStats {
        player_id,
        matches_played: n,
        wins,
        losses,
        draws,
        points_for,
        points_against,
        avg_points_for: if n > 0 {
            points_for as f64 / n as f64
        } else {
            0.0
        },
        win_rate: if n > 0 { wins as f64 / n as f64 } else { 0.0 },
        disponibilites_declarees: dispo_declarees,
        taux_disponible: if dispo_declarees > 0 {
            dispo_ok as f64 / dispo_declarees as f64
        } else {
            0.0
        },
    }
}

/// Stats d'un club : matchs terminés de toutes ses équipes.
pub fn compute_club_stats(
    club_id: Uuid,
    team_ids: &[Uuid],
    teams_count: i64,
    players_count: i64,
    matches: &[Match],
) -> ClubStats {
    let played: Vec<&Match> = matches
        .iter()
        .filter(|m| m.status == MatchStatus::Completed && match_involves_team(m, team_ids))
        .collect();

    let mut wins = 0i64;
    let mut losses = 0i64;
    let mut draws = 0i64;
    let mut points_for = 0i64;
    let mut points_against = 0i64;
    for m in &played {
        let my_team = if team_ids.contains(&m.team1_id) {
            m.team1_id
        } else {
            m.team2_id
        };
        let opp_points = if my_team == m.team1_id {
            m.team2_score.unwrap_or(0) as i64
        } else {
            m.team1_score.unwrap_or(0) as i64
        };
        points_for += team_points(m, &my_team);
        points_against += opp_points;
        if team_won(m, &my_team) {
            wins += 1;
        } else if m.winner == Some(MatchWinner::Draw) {
            draws += 1;
        } else {
            losses += 1;
        }
    }

    let n = played.len() as i64;
    ClubStats {
        club_id,
        teams_count,
        players_count,
        matches_played: n,
        wins,
        losses,
        draws,
        points_for,
        points_against,
        win_rate: if n > 0 { wins as f64 / n as f64 } else { 0.0 },
    }
}

/// Stats d'une compétition : répartition des statuts + scoring.
pub fn compute_competition_stats(competition_id: Uuid, matches: &[Match]) -> CompetitionStats {
    let mut total = 0i64;
    let mut completed = 0i64;
    let mut in_progress = 0i64;
    let mut scheduled = 0i64;
    let mut verified = 0i64;
    let mut sum_points = 0i64;
    let mut best = 0i64;
    for m in matches {
        total += 1;
        match m.status {
            MatchStatus::Completed => {
                completed += 1;
                if m.verified {
                    verified += 1;
                }
                let total_points =
                    m.team1_score.unwrap_or(0) as i64 + m.team2_score.unwrap_or(0) as i64;
                sum_points += total_points;
                if total_points > best {
                    best = total_points;
                }
            }
            MatchStatus::InProgress => in_progress += 1,
            _ => scheduled += 1,
        }
    }
    CompetitionStats {
        competition_id,
        total_matches: total,
        completed,
        in_progress,
        scheduled,
        verified,
        avg_total_points: if completed > 0 {
            sum_points as f64 / completed as f64
        } else {
            0.0
        },
        best_total_points: best,
    }
}

/// Compte les dispo par statut (récap d'un match).
pub fn summarize_availabilities(disponibilites: &[MatchAvailability]) -> (i64, i64, i64, i64) {
    let mut dispo = 0i64;
    let mut indispo = 0i64;
    let mut incertain = 0i64;
    for d in disponibilites {
        match d.status {
            AvailabilityStatus::Disponible => dispo += 1,
            AvailabilityStatus::Indisponible => indispo += 1,
            AvailabilityStatus::Incertain => incertain += 1,
        }
    }
    (disponibilites.len() as i64, dispo, indispo, incertain)
}

/// Filtre insensible à la casse d'une liste de chaînes candidates.
pub fn matches_query(haystack: &str, query: &str) -> bool {
    haystack.to_lowercase().contains(&query.to_lowercase())
}

#[cfg(test)]
mod tests;
