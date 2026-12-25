use super::*;
use palet_shared::{CompetitionType, MancheScore};
use time::OffsetDateTime;

#[allow(clippy::too_many_arguments)]
fn mk_match(
    id: Uuid,
    t1: Uuid,
    t2: Uuid,
    s1: i32,
    s2: i32,
    winner: Option<MatchWinner>,
    status: MatchStatus,
    verified: bool,
) -> Match {
    let now = OffsetDateTime::now_utc();
    Match {
        id,
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(1),
        phase: None,
        round: None,
        team1_id: t1,
        team2_id: t2,
        team1_score: Some(s1),
        team2_score: Some(s2),
        winner,
        manches: Some(vec![MancheScore {
            number: 1,
            team1: s1,
            team2: s2,
            winner: None,
        }]),
        best_of: Some(13),
        current_manche: Some(1),
        current_scores: None,
        status,
        verified,
        verified_by: None,
        verified_at: None,
        date: now,
        time: None,
        location: None,
        duration: None,
        created_at: now,
        updated_at: now,
        started_at: None,
        ended_at: None,
    }
}

#[test]
fn player_stats_count_only_completed_and_wins() {
    let team_a = Uuid::new_v4();
    let team_b = Uuid::new_v4();
    let player = Uuid::new_v4();
    let matches = vec![
        mk_match(
            Uuid::new_v4(),
            team_a,
            team_b,
            13,
            9,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            true,
        ),
        mk_match(
            Uuid::new_v4(),
            team_b,
            team_a,
            13,
            7,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            true,
        ), // team_b gagne -> défaite pour A
        mk_match(
            Uuid::new_v4(),
            team_a,
            team_b,
            0,
            0,
            None,
            MatchStatus::Scheduled,
            false,
        ), // pas joué
    ];
    let stats = compute_player_stats(player, &[team_a], &matches, &[]);
    assert_eq!(stats.matches_played, 2);
    assert_eq!(stats.wins, 1);
    assert_eq!(stats.losses, 1);
    assert_eq!(stats.points_for, 20); // 13 + 7
    assert_eq!(stats.points_against, 22); // 9 + 13
    assert!((stats.win_rate - 0.5).abs() < 1e-9);
    assert!((stats.avg_points_for - 10.0).abs() < 1e-9);
}

#[test]
fn player_stats_taux_disponible() {
    let player = Uuid::new_v4();
    let m = Uuid::new_v4();
    let dispo = vec![
        MatchAvailability {
            match_id: m,
            player_id: player,
            status: AvailabilityStatus::Disponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        MatchAvailability {
            match_id: m,
            player_id: player,
            status: AvailabilityStatus::Incertain,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        MatchAvailability {
            match_id: m,
            player_id: player,
            status: AvailabilityStatus::Indisponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        MatchAvailability {
            match_id: m,
            player_id: player,
            status: AvailabilityStatus::Disponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
    ];
    let stats = compute_player_stats(player, &[], &[], &dispo);
    assert_eq!(stats.disponibilites_declarees, 4);
    assert!((stats.taux_disponible - 0.5).abs() < 1e-9);
}

#[test]
fn club_stats_aggregate_teams() {
    let team_a = Uuid::new_v4();
    let team_b = Uuid::new_v4();
    let team_x = Uuid::new_v4(); // autre club
    let club = Uuid::new_v4();
    let matches = vec![
        mk_match(
            Uuid::new_v4(),
            team_a,
            team_x,
            13,
            5,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            true,
        ),
        mk_match(
            Uuid::new_v4(),
            team_x,
            team_b,
            13,
            11,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            false,
        ),
        mk_match(
            Uuid::new_v4(),
            team_x,
            Uuid::new_v4(),
            13,
            0,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            false,
        ), // hors club
    ];
    let stats = compute_club_stats(club, &[team_a, team_b], 2, 6, &matches);
    assert_eq!(stats.matches_played, 2);
    assert_eq!(stats.wins, 1);
    assert_eq!(stats.losses, 1);
    assert_eq!(stats.points_for, 24);
    assert_eq!(stats.teams_count, 2);
    assert_eq!(stats.players_count, 6);
}

#[test]
fn competition_stats_status_and_scoring() {
    let comp = Uuid::new_v4();
    let t1 = Uuid::new_v4();
    let t2 = Uuid::new_v4();
    let matches = vec![
        mk_match(
            Uuid::new_v4(),
            t1,
            t2,
            13,
            9,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            true,
        ),
        mk_match(
            Uuid::new_v4(),
            t1,
            t2,
            15,
            12,
            Some(MatchWinner::Team1),
            MatchStatus::Completed,
            false,
        ),
        mk_match(
            Uuid::new_v4(),
            t1,
            t2,
            0,
            0,
            None,
            MatchStatus::InProgress,
            false,
        ),
        mk_match(
            Uuid::new_v4(),
            t1,
            t2,
            0,
            0,
            None,
            MatchStatus::Scheduled,
            false,
        ),
    ];
    let stats = compute_competition_stats(comp, &matches);
    assert_eq!(stats.total_matches, 4);
    assert_eq!(stats.completed, 2);
    assert_eq!(stats.in_progress, 1);
    assert_eq!(stats.scheduled, 1);
    assert_eq!(stats.verified, 1);
    assert!((stats.avg_total_points - 24.5).abs() < 1e-9); // (22 + 27) / 2
    assert_eq!(stats.best_total_points, 27);
}

#[test]
fn summarize_counts_by_status() {
    let m = Uuid::new_v4();
    let p = Uuid::new_v4();
    let list = vec![
        MatchAvailability {
            match_id: m,
            player_id: p,
            status: AvailabilityStatus::Disponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        MatchAvailability {
            match_id: m,
            player_id: p,
            status: AvailabilityStatus::Disponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        MatchAvailability {
            match_id: m,
            player_id: p,
            status: AvailabilityStatus::Indisponible,
            commentaire: None,
            updated_at: OffsetDateTime::now_utc(),
        },
    ];
    assert_eq!(summarize_availabilities(&list), (3, 2, 1, 0));
    assert_eq!(summarize_availabilities(&[]), (0, 0, 0, 0));
}

#[test]
fn matches_query_is_case_insensitive() {
    assert!(matches_query("La Roche-sur-Yon Palet Club", "roche"));
    assert!(matches_query("LRPC", "lrpc"));
    assert!(!matches_query("LRPC", "challans"));
}
