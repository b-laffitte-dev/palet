use super::*;
use palet_shared::{
    ChampionshipTeam, CompetitionStatus, CurrentScores, Division, MancheScore, MatchWinner,
    TeamClassificationStatus, TeamStats,
};
use time::OffsetDateTime;

/// Ids de ligues déterministes pour les tests (remplacent les anciens
/// textes « Deux-Sèvres » / « Vendée » portés par les fixtures).
fn home_league_id() -> Uuid {
    Uuid::from_u128(0x1)
}

fn vendee_league_id() -> Uuid {
    Uuid::from_u128(0x2)
}

fn league_id_of(name: &str) -> Uuid {
    if name == HOME_LEAGUE {
        home_league_id()
    } else {
        vendee_league_id()
    }
}

/// Map `league_id → nom` miroir du référentiel `GET /leagues`.
fn test_league_names() -> HashMap<Uuid, String> {
    HashMap::from([
        (home_league_id(), HOME_LEAGUE.to_string()),
        (vendee_league_id(), "Vendée".to_string()),
    ])
}

fn test_division(name: &str, league: &str) -> Division {
    let now = OffsetDateTime::now_utc();
    Division {
        id: Uuid::new_v4(),
        name: name.to_string(),
        league_id: league_id_of(league),
        season: "2026-2027".to_string(),
        position: 1,
        created_at: now,
        updated_at: now,
    }
}

fn club(id: Uuid, name: &str, city: &str) -> Club {
    Club {
        id,
        name: name.to_string(),
        nickname: None,
        code: String::new(),
        logo: None,
        address: None,
        city: city.to_string(),
        postal_code: None,
        league_id: vendee_league_id(),
        divisions: vec![test_division("D1", "Vendée")],
        federation_id: None,
        status: palet_shared::ClubStatus::Active,
        players_count: 0,
        teams_count: 0,
        contact_email: None,
        contact_phone: None,
        website: None,
        social: Default::default(),
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
    }
}

fn live_match(team1: Uuid, team2: Uuid) -> Match {
    Match {
        id: Uuid::new_v4(),
        competition_id: Uuid::new_v4(),
        competition_type: CompetitionType::Championship,
        journee: Some(12),
        phase: Some("Finale".to_string()),
        round: None,
        team1_id: team1,
        team2_id: team2,
        team1_score: Some(72),
        team2_score: Some(68),
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: Some(24),
        current_scores: Some(CurrentScores {
            team1: 72,
            team2: 68,
            manche: 24,
        }),
        status: MatchStatus::InProgress,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: OffsetDateTime::now_utc(),
        time: Some("15h00".to_string()),
        location: Some("Terrain clos de La Roche-sur-Yon".to_string()),
        duration: None,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
        started_at: None,
        ended_at: None,
    }
}

#[test]
fn initials_are_two_uppercase_letters() {
    assert_eq!(initials("La Roche-sur-Yon Palet Club"), "LR");
    assert_eq!(initials("Clos Fontenois"), "CF");
    assert_eq!(initials("Luçon"), "L");
}

#[test]
fn hero_uses_live_match_and_resolves_club_names() {
    let lr = Uuid::new_v4();
    let cf = Uuid::new_v4();
    let clubs = vec![
        club(lr, "La Roche-sur-Yon Palet Club", "La Roche-sur-Yon"),
        club(cf, "Clos Fontenois", "Fontenay"),
    ];
    let m = live_match(lr, cf);

    let hero = build_hero(Some(&m), &clubs, None).expect("hero");

    assert!(hero.live);
    assert_eq!(hero.badge, "LIVE — Manche 24");
    assert_eq!(hero.team1.name, "La Roche-sur-Yon Palet Club");
    assert_eq!(hero.team1.abbr, "LR");
    assert_eq!(hero.team1.score, Some(72));
    assert_eq!(hero.team2.score, Some(68));
    assert!(hero.kicker.contains("FINALE"));
    assert_eq!(hero.info, "Terrain clos de La Roche-sur-Yon");
}

fn division(name: &str, position: i32) -> Division {
    division_in(name, position, HOME_LEAGUE)
}

fn division_in(name: &str, position: i32, league: &str) -> Division {
    Division {
        id: Uuid::new_v4(),
        name: name.to_string(),
        league_id: league_id_of(league),
        season: "2026-2027".to_string(),
        position,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
    }
}

fn classification_of(
    division_name: &str,
    journee: i32,
    team_id: Uuid,
) -> ChampionshipClassification {
    ChampionshipClassification {
        division: division_name.to_string(),
        journee,
        updated_at: OffsetDateTime::now_utc(),
        teams: vec![ChampionshipTeam {
            position: 1,
            team_id,
            stats: TeamStats {
                matches: 2,
                wins: 2,
                draws: 0,
                losses: 0,
                points_for: 26,
                points_against: 10,
                diff: 16,
                points: 6,
                win_rate: 100.0,
            },
            form: vec![MatchResult::Win],
            status: TeamClassificationStatus::Qualified,
        }],
    }
}

fn championship_fixture(divisions: Vec<String>) -> Championship {
    Championship {
        id: Uuid::new_v4(),
        name: "Championnat Deux-Sèvres".to_string(),
        code: None,
        season: "2026-2027".to_string(),
        description: None,
        league_id: home_league_id(),
        divisions,
        total_journees: 14,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: palet_shared::ClassificationPrimary::Points,
            secondary: palet_shared::ClassificationSecondary::Diff,
            tertiary: palet_shared::ClassificationTertiary::PointsFor,
        },
        status: CompetitionStatus::InProgress,
        current_journee: Some(3),
        current_phase: None,
        organizer_id: Uuid::new_v4(),
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
    }
}

#[test]
fn standings_map_zones_and_stats() {
    let team_id = Uuid::new_v4();
    let clubs = vec![club(team_id, "Luçon Palet Club", "Luçon")];
    let team = ChampionshipTeam {
        position: 1,
        team_id,
        stats: TeamStats {
            matches: 12,
            wins: 10,
            draws: 0,
            losses: 2,
            points_for: 500,
            points_against: 416,
            diff: 84,
            points: 30,
            win_rate: 83.3,
        },
        form: vec![MatchResult::Win, MatchResult::Loss],
        status: TeamClassificationStatus::Qualified,
    };
    let classification = vec![ChampionshipClassification {
        division: "D1".to_string(),
        journee: 12,
        updated_at: OffsetDateTime::now_utc(),
        teams: vec![team],
    }];

    let league_names = test_league_names();
    let divisions = resolve_divisions(&[], None, &classification, &league_names);
    let mut by_league = HashMap::new();
    by_league.insert(String::new(), classification.clone());
    let (title, subtitle, tabs) = build_tabs(&divisions, &by_league, &clubs, None);

    assert!(title.contains("CHAMPIONNAT"));
    assert!(subtitle.contains("12 journées"));
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0].name, "D1");
    assert_eq!(tabs[0].label, "D1");
    assert_eq!(tabs[0].journee, Some(12));
    let rows = &tabs[0].rows;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].club, "Luçon Palet Club");
    assert_eq!(rows[0].abbr, "LP");
    assert_eq!(rows[0].points, 30);
    assert_eq!(rows[0].diff, 84);
    assert_eq!(rows[0].zone, Zone::Qualif);
    assert_eq!(rows[0].form.len(), 2);
}

#[test]
fn tabs_follow_dynamic_divisions_and_allow_empty_classification() {
    let team_id = Uuid::new_v4();
    let clubs = vec![club(team_id, "Luçon Palet Club", "Luçon")];
    let classification = vec![ChampionshipClassification {
        division: "D1".to_string(),
        journee: 3,
        updated_at: OffsetDateTime::now_utc(),
        teams: vec![ChampionshipTeam {
            position: 1,
            team_id,
            stats: TeamStats {
                matches: 2,
                wins: 2,
                draws: 0,
                losses: 0,
                points_for: 26,
                points_against: 10,
                diff: 16,
                points: 6,
                win_rate: 100.0,
            },
            form: vec![MatchResult::Win, MatchResult::Win],
            status: TeamClassificationStatus::Qualified,
        }],
    }];
    let db = vec![division("D1", 1), division("D2", 2), division("D3", 3)];

    let league_names = test_league_names();
    let divisions = resolve_divisions(&db, None, &classification, &league_names);
    assert_eq!(
        divisions,
        vec![
            ("D1".to_string(), HOME_LEAGUE.to_string()),
            ("D2".to_string(), HOME_LEAGUE.to_string()),
            ("D3".to_string(), HOME_LEAGUE.to_string()),
        ]
    );

    let mut by_league = HashMap::new();
    by_league.insert(HOME_LEAGUE.to_string(), classification.clone());
    let (_, _, tabs) = build_tabs(&divisions, &by_league, &clubs, None);

    assert_eq!(tabs.len(), 3);
    assert_eq!(tabs[0].name, "D1");
    assert_eq!(tabs[0].rows.len(), 1);
    assert!(tabs[1].rows.is_empty());
    assert_eq!(tabs[1].journee, None);
    assert_eq!(tabs[2].name, "D3");
}

#[test]
fn tabs_look_up_classification_in_their_own_league() {
    let lucon = Uuid::new_v4();
    let challans = Uuid::new_v4();
    let clubs = vec![
        club(lucon, "Luçon Palet Club", "Luçon"),
        club(challans, "Challans Sport Palet", "Challans"),
    ];
    let db = vec![
        division_in("D1", 1, HOME_LEAGUE),
        division_in("D1", 1, "Vendée"),
    ];
    let mut by_league: HashMap<String, Vec<ChampionshipClassification>> = HashMap::new();
    by_league.insert(
        HOME_LEAGUE.to_string(),
        vec![classification_of("D1", 7, lucon)],
    );
    by_league.insert(
        "Vendée".to_string(),
        vec![classification_of("D1", 9, challans)],
    );

    let league_names = test_league_names();
    let divisions = resolve_divisions(&db, None, &[], &league_names);
    let (_, _, tabs) = build_tabs(&divisions, &by_league, &clubs, None);

    assert_eq!(tabs.len(), 2);
    // Same division name in two leagues: the label disambiguates.
    assert_eq!(tabs[0].label, format!("D1 ({HOME_LEAGUE})"));
    assert_eq!(tabs[1].label, "D1 (Vendée)");
    assert_eq!(tabs[0].rows[0].club, "Luçon Palet Club");
    assert_eq!(tabs[0].journee, Some(7));
    assert_eq!(tabs[1].rows[0].club, "Challans Sport Palet");
    assert_eq!(tabs[1].journee, Some(9));
}

#[test]
fn division_labels_add_league_only_on_name_collision() {
    let divisions = vec![
        ("D1".to_string(), HOME_LEAGUE.to_string()),
        ("D1".to_string(), "Vendée".to_string()),
        ("D2".to_string(), HOME_LEAGUE.to_string()),
    ];

    assert_eq!(
        division_labels(&divisions),
        vec![
            format!("D1 ({HOME_LEAGUE})"),
            "D1 (Vendée)".to_string(),
            "D2".to_string(),
        ]
    );
}

#[test]
fn resolve_divisions_prefers_db_then_championship_then_classification() {
    let classification = vec![ChampionshipClassification {
        division: "D9".to_string(),
        journee: 1,
        updated_at: OffsetDateTime::now_utc(),
        teams: vec![],
    }];
    let championship = championship_fixture(vec!["D1".to_string(), "D2".to_string()]);
    let league_names = test_league_names();

    assert_eq!(
        resolve_divisions(&[], None, &classification, &league_names),
        vec![("D9".to_string(), String::new())]
    );
    assert_eq!(
        resolve_divisions(&[], Some(&championship), &classification, &league_names),
        vec![
            ("D1".to_string(), HOME_LEAGUE.to_string()),
            ("D2".to_string(), HOME_LEAGUE.to_string()),
        ]
    );
    let db = vec![division("D5", 1)];
    assert_eq!(
        resolve_divisions(&db, Some(&championship), &classification, &league_names),
        vec![("D5".to_string(), HOME_LEAGUE.to_string())]
    );
}

#[test]
fn scheduled_matches_become_upcoming_events() {
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let clubs = vec![
        club(a, "Challans Sport Palet", "Challans"),
        club(b, "Montaigu PC", "Montaigu"),
    ];
    let mut m = live_match(a, b);
    m.status = MatchStatus::Scheduled;
    m.current_scores = None;

    let events = build_events(&[m], &clubs);

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].title, "Challans Sport Palet vs Montaigu PC");
    assert_eq!(events[0].tag, "CHAMPIONNAT");
    assert_eq!(events[0].pill, "À VENIR");
}

#[test]
fn championship_status_filter_keeps_in_progress_first() {
    let mut pending = Championship {
        id: Uuid::new_v4(),
        name: "D2".to_string(),
        code: None,
        season: "2025-2026".to_string(),
        description: None,
        league_id: vendee_league_id(),
        divisions: vec!["D2".to_string()],
        total_journees: 18,
        journee_duration: None,
        classification_rules: palet_shared::ClassificationRules {
            primary: palet_shared::ClassificationPrimary::Points,
            secondary: palet_shared::ClassificationSecondary::Diff,
            tertiary: palet_shared::ClassificationTertiary::PointsFor,
        },
        status: CompetitionStatus::Pending,
        current_journee: None,
        current_phase: None,
        organizer_id: Uuid::new_v4(),
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
    };
    let mut d1 = pending.clone();
    d1.name = "D1".to_string();
    d1.divisions = vec!["D1".to_string()];
    d1.status = CompetitionStatus::InProgress;
    pending.status = CompetitionStatus::Completed;

    let picked = pick_championship(&[pending, d1.clone()]).expect("championship");
    assert_eq!(picked.name, "D1");
    assert_eq!(picked.status, CompetitionStatus::InProgress);
}

// ===== Carrousel des journées en cours =====

fn club_in(id: Uuid, name: &str, division: &str, league: &str) -> Club {
    let mut c = club(id, name, "ville");
    c.divisions = vec![test_division(division, league)];
    c.league_id = league_id_of(league);
    c
}

fn match_fixture(team1: Uuid, team2: Uuid, journee: i32, status: MatchStatus) -> Match {
    let mut m = live_match(team1, team2);
    m.journee = Some(journee);
    m.status = status;
    // Les vrais matchs ont `time = None` : l'heure est dans `date`.
    m.time = None;
    m.date = time::macros::datetime!(2026-11-08 14:30:00 UTC);
    match &status {
        MatchStatus::InProgress => {
            m.manches = Some(vec![
                MancheScore {
                    number: 1,
                    team1: 6,
                    team2: 4,
                    winner: None,
                },
                MancheScore {
                    number: 2,
                    team1: 72,
                    team2: 68,
                    winner: None,
                },
            ]);
        }
        MatchStatus::Scheduled => {
            // L'API renvoie current_scores à 0 même sans manche jouée.
            m.current_scores = Some(CurrentScores {
                team1: 0,
                team2: 0,
                manche: 0,
            });
            m.current_manche = Some(0);
            m.team1_score = None;
            m.team2_score = None;
        }
        MatchStatus::Completed => {
            m.current_scores = Some(CurrentScores {
                team1: 0,
                team2: 0,
                manche: 0,
            });
            m.current_manche = Some(0);
            m.team1_score = Some(13);
            m.team2_score = Some(8);
            m.winner = Some(MatchWinner::Team1);
        }
        _ => {
            m.current_scores = None;
            m.current_manche = None;
        }
    }
    m
}

fn championship_in(league: &str, journee: i32) -> Championship {
    let mut c = championship_fixture(vec!["D1".to_string()]);
    c.league_id = league_id_of(league);
    c.current_journee = Some(journee);
    c.status = CompetitionStatus::InProgress;
    c
}

struct CarouselFixture {
    clubs: Vec<Club>,
    matchs: Vec<Match>,
    championships: Vec<Championship>,
    order: Vec<(String, String)>,
}

fn carousel_fixture() -> CarouselFixture {
    let herbiers = Uuid::new_v4();
    let challans = Uuid::new_v4();
    let lucon = Uuid::new_v4();
    let airvault = Uuid::new_v4();
    let cerizay = Uuid::new_v4();
    let niort = Uuid::new_v4();
    let clubs = vec![
        club_in(herbiers, "Les Herbiers Palet", "D1", "Vendée"),
        club_in(challans, "Challans Sport Palet", "D1", "Vendée"),
        club_in(lucon, "Luçon Palet Club", "D1", "Vendée"),
        club_in(airvault, "Airvault Palet Club", "D2", HOME_LEAGUE),
        club_in(cerizay, "Cerizay Palet Club", "D2", HOME_LEAGUE),
        club_in(niort, "Niort Palet Club", "D1", HOME_LEAGUE),
    ];
    let matchs = vec![
        // Journée 7 en cours en Vendée : 1 live + 1 à venir.
        match_fixture(challans, herbiers, 7, MatchStatus::InProgress),
        match_fixture(lucon, herbiers, 7, MatchStatus::Scheduled),
        // Journée 3 en cours dans les Deux-Sèvres.
        match_fixture(airvault, cerizay, 3, MatchStatus::Scheduled),
        // Hors journées en cours : J8 (à venir) et J6 (terminée) en Vendée.
        match_fixture(herbiers, challans, 8, MatchStatus::Scheduled),
        match_fixture(herbiers, lucon, 6, MatchStatus::Completed),
    ];
    let championships = vec![
        championship_in("Vendée", 7),
        championship_in(HOME_LEAGUE, 3),
    ];
    let order = vec![
        ("D1".to_string(), HOME_LEAGUE.to_string()),
        ("D2".to_string(), HOME_LEAGUE.to_string()),
        ("D1".to_string(), "Vendée".to_string()),
    ];
    CarouselFixture {
        clubs,
        matchs,
        championships,
        order,
    }
}

#[test]
fn carousel_groupe_par_division_et_filtre_les_journees_en_cours() {
    let f = carousel_fixture();
    let league_names = test_league_names();

    let slides = build_carousel(
        &f.matchs,
        &f.clubs,
        &f.championships,
        &f.order,
        &league_names,
    );

    // J8 et J6 sont exclus : seules les journées en cours (7 Vendée, 3 79).
    assert_eq!(slides.len(), 2, "slides: {slides:?}");
    // Ordre imposé par `order` : D2 Deux-Sèvres (position 1) avant D1 Vendée (position 2).
    assert_eq!(slides[0].name, "D2");
    assert_eq!(slides[0].league, HOME_LEAGUE);
    assert_eq!(slides[0].journee, Some(3));
    assert_eq!(slides[0].matches.len(), 1);
    assert_eq!(slides[1].name, "D1");
    assert_eq!(slides[1].league, "Vendée");
    assert_eq!(slides[1].journee, Some(7));
    assert_eq!(slides[1].matches.len(), 2);
    // Labels sans collision de nom.
    assert_eq!(slides[0].label, "D2");
    assert_eq!(slides[1].label, "D1");
}

#[test]
fn carousel_trie_live_puis_scheduled_puis_termine_avec_labels() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let challans = f.clubs[1].id;
    let lucon = f.clubs[2].id;
    let done = match_fixture(herbiers, lucon, 7, MatchStatus::Completed);
    let live = match_fixture(challans, herbiers, 7, MatchStatus::InProgress);
    let id_live = live.id;
    let matchs = vec![
        done,
        match_fixture(lucon, herbiers, 7, MatchStatus::Scheduled),
        live,
    ];

    let slides = build_carousel(&matchs, &f.clubs, &f.championships, &f.order, &league_names);

    assert_eq!(slides.len(), 1);
    let matches = &slides[0].matches;
    assert_eq!(matches.len(), 3);
    assert!(matches[0].live);
    assert_eq!(matches[0].status_label, "EN DIRECT");
    assert!(
        matches[0].meta.contains("Manche 24"),
        "meta: {}",
        matches[0].meta
    );
    assert_eq!(matches[0].score1, Some(72));
    assert_eq!(matches[0].score2, Some(68));
    assert_eq!(matches[0].abbr1, "CS");
    // Détail du match sélectionné : id, manches, date, best_of.
    assert_eq!(matches[0].id, id_live);
    assert_eq!(matches[0].manches.len(), 2);
    assert_eq!(matches[0].manches[0].number, 1);
    assert_eq!(matches[0].manches[0].team1, 6);
    assert_eq!(matches[0].date_label, "08/11/2026");
    assert_eq!(matches[0].best_of, Some(13));
    assert_eq!(matches[1].status_label, "À VENIR");
    assert!(!matches[1].live);
    // current_scores à 0 ne doit pas masquer l'absence de score.
    assert_eq!(matches[1].score1, None);
    assert_eq!(matches[1].score2, None);
    // Heure retombe sur `date` quand `time` est absent.
    assert!(
        matches[1].meta.contains("14h30"),
        "meta: {}",
        matches[1].meta
    );
    assert_eq!(matches[2].status_label, "TERMINÉ");
    assert_eq!(matches[2].score1, Some(13));
    assert_eq!(
        matches[2].winner_name.as_deref(),
        Some("Les Herbiers Palet")
    );
}

#[test]
fn carousel_fallback_sur_journee_max_quand_aucun_championnat_en_cours() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let challans = f.clubs[1].id;
    let lucon = f.clubs[2].id;
    let matchs = vec![
        match_fixture(herbiers, lucon, 5, MatchStatus::Scheduled),
        match_fixture(challans, herbiers, 8, MatchStatus::InProgress),
        match_fixture(herbiers, challans, 6, MatchStatus::Completed),
    ];
    let mut pending = championship_fixture(vec!["D1".to_string()]);
    pending.status = CompetitionStatus::Pending;
    pending.current_journee = None;

    let slides = build_carousel(&matchs, &f.clubs, &[pending], &f.order, &league_names);

    // Fallback : plus grande journée avec des matchs non terminés = 8.
    assert_eq!(slides.len(), 1);
    assert_eq!(slides[0].journee, Some(8));
    assert_eq!(slides[0].matches.len(), 1);
    assert!(slides[0].matches[0].live);
}

#[test]
fn carousel_desambigue_les_labels_en_cas_de_collision_de_nom() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let niort = f.clubs[5].id;
    let airvault = f.clubs[3].id;
    // Même journée en cours (7) dans les deux ligues, et même nom de
    // division (D1) des deux côtés.
    let matchs = vec![
        match_fixture(herbiers, f.clubs[2].id, 7, MatchStatus::Scheduled),
        match_fixture(niort, airvault, 7, MatchStatus::Scheduled),
    ];
    let championships = vec![
        championship_in("Vendée", 7),
        championship_in(HOME_LEAGUE, 7),
    ];

    let slides = build_carousel(&matchs, &f.clubs, &championships, &f.order, &league_names);

    assert_eq!(slides.len(), 2);
    let labels: Vec<&str> = slides.iter().map(|s| s.label.as_str()).collect();
    assert!(labels.contains(&"D1 (Vendée)"), "labels: {labels:?}");
    assert!(
        labels.contains(&format!("D1 ({HOME_LEAGUE})").as_str()),
        "labels: {labels:?}"
    );
}

#[test]
fn carousel_est_vide_quand_aucun_match_sur_les_journees_en_cours() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let challans = f.clubs[1].id;
    let matchs = vec![match_fixture(herbiers, challans, 6, MatchStatus::Completed)];

    let slides = build_carousel(&matchs, &f.clubs, &f.championships, &f.order, &league_names);

    assert!(slides.is_empty(), "slides: {slides:?}");
}

#[test]
fn carousel_match_expose_when_location_et_finished() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let challans = f.clubs[1].id;
    let lucon = f.clubs[2].id;
    let matchs = vec![
        match_fixture(challans, herbiers, 7, MatchStatus::InProgress),
        match_fixture(lucon, herbiers, 7, MatchStatus::Scheduled),
        match_fixture(herbiers, lucon, 7, MatchStatus::Completed),
    ];

    let slides = build_carousel(&matchs, &f.clubs, &f.championships, &f.order, &league_names);
    let matches = &slides[0].matches;

    assert_eq!(matches[0].when, "Manche 24");
    assert_eq!(matches[0].location, "Terrain clos de La Roche-sur-Yon");
    assert!(matches[0].meta.contains("Manche 24"));
    assert!(!matches[0].finished);
    assert_eq!(matches[1].when, "14h30");
    assert!(!matches[1].finished);
    assert!(matches[2].finished);
}

#[test]
fn hero_from_carousel_reprend_la_forme_du_hero() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let challans = f.clubs[1].id;
    let herbiers = f.clubs[0].id;
    let matchs = vec![match_fixture(
        challans,
        herbiers,
        7,
        MatchStatus::InProgress,
    )];
    let slides = build_carousel(&matchs, &f.clubs, &f.championships, &f.order, &league_names);
    let m = slides[0].matches[0].clone();
    let sel = CarouselSelection {
        division: slides[0].label.clone(),
        journee: slides[0].journee,
        m,
    };

    let hero = hero_from_carousel(&sel);

    assert_eq!(hero.kicker, "D1 — JOURNÉE 7");
    assert_eq!(hero.subtitle, "08/11/2026 · Manche 24");
    assert_eq!(hero.info, "Terrain clos de La Roche-sur-Yon");
    assert!(hero.live);
    assert!(!hero.finished);
    assert_eq!(hero.badge, "EN DIRECT");
    assert_eq!(hero.team1.name, "Challans Sport Palet");
    assert_eq!(hero.team1.abbr, "CS");
    assert_eq!(hero.team1.score, Some(72));
    assert_eq!(hero.team2.name, "Les Herbiers Palet");
    assert_eq!(hero.team2.score, Some(68));
}

#[test]
fn hero_from_carousel_match_termine_sans_lieu() {
    let f = carousel_fixture();
    let league_names = test_league_names();
    let herbiers = f.clubs[0].id;
    let lucon = f.clubs[2].id;
    let mut m = match_fixture(herbiers, lucon, 7, MatchStatus::Completed);
    m.location = None;
    let matchs = vec![m];
    let slides = build_carousel(&matchs, &f.clubs, &f.championships, &f.order, &league_names);
    let sel = CarouselSelection {
        division: "D1".to_string(),
        journee: None,
        m: slides[0].matches[0].clone(),
    };

    let hero = hero_from_carousel(&sel);

    assert_eq!(hero.kicker, "D1");
    assert!(hero.finished);
    assert_eq!(hero.badge, "TERMINÉ");
    assert_eq!(hero.info, "Terrain clos municipal");
    assert_eq!(hero.team1.score, Some(13));
}
