//! View models for the home page, mapped from the API types.
//!
//! The layout follows `docs/maquettes/homepage.png`. Only endpoints that
//! actually exist on the backend are used (`/clubs`, `/matchs`,
//! `/championnats`), so this layer is a pure transformation of their data.

use palet_shared::{
    Championship, ChampionshipClassification, Club, CompetitionType, Division, Match, MatchResult,
    MatchStatus, MatchWinner, TeamClassificationStatus,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::services::api::ApiService;
use crate::utils::leagues::{league_name, league_name_map};

/// League (département) whose divisions are shown as tabs on the home page.
/// Le nom est résolu en `league_id` via le référentiel `GET /leagues`.
pub const HOME_LEAGUE: &str = "Deux-Sèvres";

// ============================================
// VIEW MODELS (plain data, easy to render)
// ============================================

#[derive(Clone, PartialEq, Default)]
pub struct TeamSide {
    pub name: String,
    pub abbr: String,
    pub subtitle: String,
    pub score: Option<i32>,
}

#[derive(Clone, PartialEq, Default)]
pub struct HeroMatch {
    pub kicker: String,
    pub subtitle: String,
    pub info: String,
    pub live: bool,
    pub finished: bool,
    pub badge: String,
    pub team1: TeamSide,
    pub team2: TeamSide,
}

/// Une manche jouée, affichée dans le détail du match.
#[derive(Debug, Clone, PartialEq)]
pub struct CarouselManche {
    pub number: i32,
    pub team1: i32,
    pub team2: i32,
}

/// Une carte match dans le carrousel des journées en cours.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CarouselMatch {
    pub id: Uuid,
    pub team1: String,
    pub team2: String,
    pub abbr1: String,
    pub abbr2: String,
    pub score1: Option<i32>,
    pub score2: Option<i32>,
    pub status_label: String,
    pub live: bool,
    pub finished: bool,
    /// Ligne méta de la carte : « Manche 2 · Lieu » ou « 14h30 · Lieu ».
    pub meta: String,
    /// Heure ou manche en cours seule ("14h30", "Manche 2").
    pub when: String,
    pub location: String,
    /// Date du match ("08/11/2026").
    pub date_label: String,
    pub best_of: Option<i32>,
    pub manches: Vec<CarouselManche>,
    /// Nom du vainqueur quand le match est terminé.
    pub winner_name: Option<String>,
}

/// Match sélectionné dans le carrousel, remonté vers la home (pour le hero).
#[derive(Debug, Clone, PartialEq)]
pub struct CarouselSelection {
    pub division: String,
    pub journee: Option<i32>,
    pub m: CarouselMatch,
}

/// Une slide du carrousel : une division (dans une ligue) et les matchs de
/// sa journée en cours.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DivisionSlide {
    pub name: String,
    pub league: String,
    pub label: String,
    pub journee: Option<i32>,
    pub matches: Vec<CarouselMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Qualif,
    Barrage,
    Releg,
    Safe,
}

#[derive(Clone, PartialEq)]
pub struct StandingRow {
    pub position: i32,
    pub club: String,
    pub abbr: String,
    pub played: i32,
    pub wins: i32,
    pub losses: i32,
    pub diff: i32,
    pub points: i32,
    pub form: Vec<MatchResult>,
    pub zone: Zone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EventTone {
    Open,
    Championship,
    Federal,
}

#[derive(Clone, PartialEq)]
pub struct EventCard {
    pub tone: EventTone,
    pub tag: String,
    pub title: String,
    pub pill: String,
    pub date: String,
    pub location: String,
    pub details: Vec<String>,
    pub action: String,
    pub href: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Gold,
    Green,
    Amber,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    Mvp,
    TopScorer,
    Revelation,
}

#[derive(Clone, PartialEq)]
pub struct TopCard {
    pub accent: Accent,
    pub initials: String,
    pub name: String,
    pub club: String,
    pub badge: String,
    pub badge_kind: BadgeKind,
    pub stats: Vec<(String, String)>,
}

/// One standings tab: a division (any league) and its classification rows.
#[derive(Clone, PartialEq)]
pub struct DivisionTab {
    /// Division name, e.g. "D1"
    pub name: String,
    /// League (département) of the division, e.g. "Deux-Sèvres"
    pub league: String,
    /// Label shown on the tab: `name`, or `name (league)` when several
    /// leagues share the same division name.
    pub label: String,
    pub journee: Option<i32>,
    pub rows: Vec<StandingRow>,
}

/// Everything the home page needs, loaded once from the API.
#[derive(Clone, Default)]
pub struct HomeData {
    pub hero: Option<HeroMatch>,
    /// Matchs des journées en cours, regroupés par division (carrousel).
    pub slides: Vec<DivisionSlide>,
    pub championship_name: String,
    pub subtitle: String,
    /// One tab per division, all leagues (dynamic, federal space).
    pub tabs: Vec<DivisionTab>,
    pub events: Vec<EventCard>,
    pub top: Vec<TopCard>,
}

// ============================================
// HELPERS
// ============================================

/// "La Roche-sur-Yon Palet Club" -> "LR"
fn initials(name: &str) -> String {
    name.split([' ', '-', '\''])
        .filter(|word| !word.is_empty())
        .filter_map(|word| word.chars().next())
        .collect::<String>()
        .to_uppercase()
        .chars()
        .take(2)
        .collect()
}

/// Resolve a team id against the club list (championship matches oppose
/// clubs; the backend exposes no dedicated `/teams` endpoint).
fn team_label(clubs: &[Club], team_id: &Uuid) -> (String, String) {
    match clubs.iter().find(|c| c.id == *team_id) {
        Some(club) => (club.name.clone(), initials(&club.name)),
        None => {
            let short = team_id.to_string();
            let head: String = short.chars().take(8).collect();
            let abbr: String = short.chars().take(2).collect::<String>().to_uppercase();
            (format!("Équipe {head}"), abbr)
        }
    }
}

fn format_score(diff: i32) -> String {
    if diff >= 0 {
        format!("+{diff}")
    } else {
        format!("{diff}")
    }
}

fn format_match_datetime(m: &Match) -> String {
    let date = m
        .date
        .format(&time::macros::format_description!("[day]/[month]/[year]"))
        .unwrap_or_default();
    match &m.time {
        Some(time) if !time.is_empty() => format!("{date} · {time}"),
        _ => date,
    }
}

// ============================================
// LOAD + MAP
// ============================================

impl HomeData {
    pub async fn load(api: &ApiService) -> Self {
        // Each call is independent: a failing endpoint must not break the
        // whole page, so failures degrade to empty data.
        let clubs = api.get_clubs().await.unwrap_or_default();
        // Référentiel des ligues : résout `league_id` → nom affiché.
        let leagues = api.get_leagues().await.unwrap_or_default();
        let league_names = league_name_map(&leagues);
        let home_league_id = leagues.iter().find(|l| l.name == HOME_LEAGUE).map(|l| l.id);
        let live = api
            .get_matches_by_status("in_progress")
            .await
            .unwrap_or_default();
        let completed = api
            .get_matches_by_status("completed")
            .await
            .unwrap_or_default();
        let scheduled = api
            .get_matches_by_status("scheduled")
            .await
            .unwrap_or_default();
        // Home standings show the department league (Deux-Sèvres); fall back
        // to all championships while the league has none yet. The full list
        // is kept too: the carousel needs the current journee of every league.
        let all_championships = api.get_championships().await.unwrap_or_default();
        let mut championships = match home_league_id {
            Some(league_id) => api
                .get_championships_by_league(league_id)
                .await
                .unwrap_or_default(),
            None => Vec::new(),
        };
        if championships.is_empty() {
            championships = all_championships.clone();
        }

        let championship = pick_championship(&championships);
        let classification = match &championship {
            Some(c) => api
                .get_championship_classification(c.id)
                .await
                .unwrap_or_default(),
            None => Vec::new(),
        };
        // Division tabs are dynamic (managed from the federal space) and show
        // ALL divisions, every league; fall back to the championship's own
        // divisions when none are registered.
        let db_divisions = api.get_divisions(None).await.unwrap_or_default();
        let divisions = resolve_divisions(
            &db_divisions,
            championship.as_ref(),
            &classification,
            &league_names,
        );

        // One classification per league appearing in the tabs (keyed by
        // league name for display).
        let mut classification_by_league: HashMap<String, Vec<ChampionshipClassification>> =
            HashMap::new();
        let mut league_ids_in_tabs: Vec<Uuid> = Vec::new();
        if let Some(c) = &championship {
            classification_by_league.insert(
                league_name(&league_names, &c.league_id).to_string(),
                classification.clone(),
            );
            league_ids_in_tabs.push(c.league_id);
        }
        for d in &db_divisions {
            if !league_ids_in_tabs.contains(&d.league_id) {
                league_ids_in_tabs.push(d.league_id);
            }
        }
        for league_id in league_ids_in_tabs {
            let name = league_name(&league_names, &league_id).to_string();
            if classification_by_league.contains_key(&name) {
                continue;
            }
            let champs = api
                .get_championships_by_league(league_id)
                .await
                .unwrap_or_default();
            if let Some(c) = pick_championship(&champs) {
                let classif = api
                    .get_championship_classification(c.id)
                    .await
                    .unwrap_or_default();
                classification_by_league.insert(name, classif);
            }
        }

        let hero = build_hero(
            live.first().or(scheduled.first()),
            &clubs,
            championship.as_ref(),
        );
        let mut all_matches: Vec<Match> = Vec::new();
        all_matches.extend(live.iter().cloned());
        all_matches.extend(scheduled.iter().cloned());
        all_matches.extend(completed.iter().cloned());
        let slides = build_carousel(
            &all_matches,
            &clubs,
            &all_championships,
            &divisions,
            &league_names,
        );
        let (championship_name, subtitle, tabs) = build_tabs(
            &divisions,
            &classification_by_league,
            &clubs,
            championship.as_ref(),
        );
        let events = build_events(&scheduled, &clubs);
        let top = build_top(&tabs);

        HomeData {
            hero,
            slides,
            championship_name,
            subtitle,
            tabs,
            events,
            top,
        }
    }
}

/// Prefer a championship in progress, then one with a D1 division, then any.
fn pick_championship(championships: &[Championship]) -> Option<Championship> {
    championships
        .iter()
        .find(|c| c.status == palet_shared::CompetitionStatus::InProgress)
        .or_else(|| {
            championships
                .iter()
                .find(|c| c.divisions.iter().any(|d| d == "D1"))
        })
        .or_else(|| championships.first())
        .cloned()
}

fn hero_scores(m: &Match) -> (Option<i32>, Option<i32>, Option<i32>) {
    match &m.current_scores {
        Some(cs) => (Some(cs.team1), Some(cs.team2), Some(cs.manche)),
        None => (m.team1_score, m.team2_score, m.current_manche),
    }
}

fn hero_badge(live: bool, finished: bool, manche: Option<i32>) -> String {
    if live {
        format!("LIVE — Manche {}", manche.unwrap_or(1))
    } else if finished {
        "TERMINÉ".to_string()
    } else {
        "À VENIR".to_string()
    }
}

fn hero_kicker(m: &Match, championship: Option<&Championship>) -> String {
    let base = if m.status == MatchStatus::InProgress {
        "MATCH EN DIRECT".to_string()
    } else if m.status == MatchStatus::Completed {
        "DERNIER RÉSULTAT".to_string()
    } else {
        "PROCHAIN MATCH".to_string()
    };
    let kicker = match (&m.phase, &m.round, m.journee) {
        (Some(phase), _, _) => phase.to_uppercase(),
        (_, Some(round), _) => round.to_uppercase(),
        (_, _, Some(j)) => format!("JOURNÉE {j}"),
        _ => base,
    };
    match championship {
        Some(c) => format!("{} — {}", kicker, c.name.to_uppercase()),
        None => kicker,
    }
}

fn team_side(clubs: &[Club], team_id: &Uuid, subtitle: &str, score: Option<i32>) -> TeamSide {
    let (name, abbr) = team_label(clubs, team_id);
    TeamSide {
        name,
        abbr,
        subtitle: subtitle.to_string(),
        score,
    }
}

fn build_hero(
    m: Option<&Match>,
    clubs: &[Club],
    championship: Option<&Championship>,
) -> Option<HeroMatch> {
    let m = m?;
    let (score1, score2, manche) = hero_scores(m);
    let live = m.status == MatchStatus::InProgress;
    let finished = m.status == MatchStatus::Completed;

    Some(HeroMatch {
        kicker: hero_kicker(m, championship),
        subtitle: format_match_datetime(m),
        info: m
            .location
            .clone()
            .unwrap_or_else(|| "Terrain clos municipal".to_string()),
        live,
        finished,
        badge: hero_badge(live, finished, manche),
        team1: team_side(clubs, &m.team1_id, "Équipe 1", score1),
        team2: team_side(clubs, &m.team2_id, "Équipe 2", score2),
    })
}

// ============================================
// CAROUSEL — matchs des journées en cours, par division
// ============================================

/// Journée en cours par ligue : `current_journee` de chaque championnat en
/// cours (plusieurs ligues peuvent avoir une journée en cours en même temps).
/// Indexé par nom de ligue (résolu depuis `league_id`).
fn current_journees_by_league(
    championships: &[Championship],
    league_names: &HashMap<Uuid, String>,
) -> HashMap<String, i32> {
    let mut by_league = HashMap::new();
    for c in championships {
        if c.status == palet_shared::CompetitionStatus::InProgress {
            if let Some(j) = c.current_journee {
                by_league
                    .entry(league_name(league_names, &c.league_id).to_string())
                    .or_insert(j);
            }
        }
    }
    by_league
}

/// Fallback quand aucun championnat n'est en cours : la plus grande journée
/// ayant encore des matchs non terminés.
fn fallback_journee(matches: &[&Match]) -> Option<i32> {
    matches
        .iter()
        .filter(|m| !matches!(m.status, MatchStatus::Completed | MatchStatus::Cancelled))
        .filter_map(|m| m.journee)
        .max()
}

/// Ordre d'affichage dans une slide : live d'abord, puis à venir, puis terminés.
fn match_rank(m: &Match) -> u8 {
    match m.status {
        MatchStatus::InProgress => 0,
        MatchStatus::Scheduled => 1,
        MatchStatus::Completed => 2,
        MatchStatus::Disputed => 3,
        MatchStatus::Postponed => 4,
        MatchStatus::Cancelled => 5,
    }
}

fn carousel_status_label(m: &Match) -> (String, bool) {
    let (label, live) = match m.status {
        MatchStatus::InProgress => ("EN DIRECT", true),
        MatchStatus::Scheduled => ("À VENIR", false),
        MatchStatus::Completed => ("TERMINÉ", false),
        MatchStatus::Postponed => ("REPORTÉ", false),
        MatchStatus::Cancelled => ("ANNULÉ", false),
        MatchStatus::Disputed => ("CONTESTÉ", false),
    };
    (label.to_string(), live)
}

/// Scores affichés sur la carte : le score live (`current_scores`) uniquement
/// quand le match est en cours — l'API renvoie `current_scores = 0-0` même
/// pour les matchs planifiés/terminés, ce qui masquerait le vrai score.
fn carousel_scores(m: &Match) -> (Option<i32>, Option<i32>) {
    match (&m.current_scores, &m.status) {
        (Some(cs), MatchStatus::InProgress) => (Some(cs.team1), Some(cs.team2)),
        _ => (m.team1_score, m.team2_score),
    }
}

/// Partie « quand » (manche en cours, ou heure) et lieu d'un match.
fn carousel_when_location(m: &Match) -> (String, String) {
    let when = if m.status == MatchStatus::InProgress {
        m.current_scores
            .as_ref()
            .map(|cs| cs.manche)
            .or(m.current_manche)
            .filter(|n| *n > 0)
            .map(|n| format!("Manche {n}"))
            .unwrap_or_default()
    } else {
        // `time` n'est pas toujours renseigné : retombe sur l'heure de `date`.
        m.time
            .as_ref()
            .filter(|t| !t.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                m.date
                    .format(&time::macros::format_description!("[hour]h[minute]"))
                    .unwrap_or_default()
            })
    };
    let location = m
        .location
        .clone()
        .filter(|l| !l.is_empty())
        .unwrap_or_default();
    (when, location)
}

fn carousel_match(m: &Match, clubs: &[Club]) -> CarouselMatch {
    let (name1, abbr1) = team_label(clubs, &m.team1_id);
    let (name2, abbr2) = team_label(clubs, &m.team2_id);
    let (status_label, live) = carousel_status_label(m);
    let (score1, score2) = carousel_scores(m);
    let (when, location) = carousel_when_location(m);
    let meta = match (when.is_empty(), location.is_empty()) {
        (true, true) => String::new(),
        (false, true) => when.clone(),
        (true, false) => location.clone(),
        (false, false) => format!("{when} · {location}"),
    };
    let winner_name = match (&m.winner, &m.status) {
        (Some(MatchWinner::Team1), MatchStatus::Completed) => Some(name1.clone()),
        (Some(MatchWinner::Team2), MatchStatus::Completed) => Some(name2.clone()),
        (Some(MatchWinner::Draw), MatchStatus::Completed) => Some("Match nul".to_string()),
        _ => None,
    };
    CarouselMatch {
        id: m.id,
        team1: name1,
        team2: name2,
        abbr1,
        abbr2,
        score1,
        score2,
        status_label,
        live,
        finished: m.status == MatchStatus::Completed,
        meta,
        when,
        location,
        date_label: m
            .date
            .format(&time::macros::format_description!("[day]/[month]/[year]"))
            .unwrap_or_default(),
        best_of: m.best_of,
        manches: m
            .manches
            .clone()
            .unwrap_or_default()
            .iter()
            .map(|s| CarouselManche {
                number: s.number,
                team1: s.team1,
                team2: s.team2,
            })
            .collect(),
        winner_name,
    }
}

/// Kicker du hero pour un match sélectionné dans le carrousel.
fn selection_kicker(sel: &CarouselSelection) -> String {
    match sel.journee {
        Some(j) => format!("{} — JOURNÉE {j}", sel.division.to_uppercase()),
        None => sel.division.to_uppercase(),
    }
}

/// Construit le [`HeroMatch`] affiché dans le hero quand on clique sur une
/// carte du carrousel (même forme que le hero alimenté par l'API).
pub fn hero_from_carousel(sel: &CarouselSelection) -> HeroMatch {
    let m = &sel.m;
    let subtitle = if m.when.is_empty() {
        m.date_label.clone()
    } else {
        format!("{} · {}", m.date_label, m.when)
    };
    HeroMatch {
        kicker: selection_kicker(sel),
        subtitle,
        info: if m.location.is_empty() {
            "Terrain clos municipal".to_string()
        } else {
            m.location.clone()
        },
        live: m.live,
        finished: m.finished,
        badge: m.status_label.clone(),
        team1: TeamSide {
            name: m.team1.clone(),
            abbr: m.abbr1.clone(),
            subtitle: "Équipe 1".to_string(),
            score: m.score1,
        },
        team2: TeamSide {
            name: m.team2.clone(),
            abbr: m.abbr2.clone(),
            subtitle: "Équipe 2".to_string(),
            score: m.score2,
        },
    }
}

/// Division et ligue d'un match, déduites du club de l'équipe 1 (les matchs de
/// championnat opposent deux clubs d'une même division). Depuis la migration
/// 0016, un club peut avoir plusieurs divisions : on retient la première par
/// ordre de position (affichage carrousel uniquement — la division réelle d'un
/// match est portée par `teams.division_id`). Le nom de ligue est résolu
/// depuis `club.league_id`.
fn match_division(
    clubs: &[Club],
    m: &Match,
    league_names: &HashMap<Uuid, String>,
) -> (String, String) {
    match clubs.iter().find(|c| c.id == m.team1_id) {
        Some(c) => (
            c.divisions
                .first()
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "Divers".to_string()),
            league_name(league_names, &c.league_id).to_string(),
        ),
        None => ("Divers".to_string(), String::new()),
    }
}

/// Construit les slides du carrousel : une par division ayant des matchs sur
/// les journées en cours (toutes ligues confondues), ordonnée comme les
/// divisions enregistrées dans l'espace fédéral.
fn build_carousel(
    matches: &[Match],
    clubs: &[Club],
    championships: &[Championship],
    divisions_order: &[(String, String)],
    league_names: &HashMap<Uuid, String>,
) -> Vec<DivisionSlide> {
    let journees = current_journees_by_league(championships, league_names);
    let fallback = fallback_journee(&matches.iter().collect::<Vec<_>>());
    let active: HashSet<i32> = if journees.is_empty() {
        fallback.into_iter().collect()
    } else {
        journees.values().copied().collect()
    };
    if active.is_empty() {
        return Vec::new();
    }

    // Grouper les matchs des journées en cours par (division, ligue).
    let mut groups: HashMap<(String, String), Vec<&Match>> = HashMap::new();
    for m in matches {
        if m.journee.is_some_and(|j| active.contains(&j)) {
            groups
                .entry(match_division(clubs, m, league_names))
                .or_default()
                .push(m);
        }
    }
    if groups.is_empty() {
        return Vec::new();
    }

    let keys: Vec<(String, String)> = groups.keys().cloned().collect();
    let labels = division_labels(&keys);

    let mut slides: Vec<DivisionSlide> = keys
        .into_iter()
        .zip(labels)
        .map(|(key, label)| {
            let mut ms = groups[&key].clone();
            ms.sort_by(|a, b| {
                match_rank(a)
                    .cmp(&match_rank(b))
                    .then_with(|| a.date.cmp(&b.date))
            });
            DivisionSlide {
                journee: journees.get(&key.1).copied().or(fallback),
                name: key.0.clone(),
                league: key.1.clone(),
                label,
                matches: ms.iter().map(|m| carousel_match(m, clubs)).collect(),
            }
        })
        .collect();

    // Ordre des slides : position des divisions enregistrées, puis le reste
    // (ex. "Divers") par ligue puis nom.
    slides.sort_by(|a, b| {
        let pos = |s: &DivisionSlide| {
            divisions_order
                .iter()
                .position(|(n, l)| *n == s.name && *l == s.league)
        };
        match (pos(a), pos(b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => (&a.league, &a.name).cmp(&(&b.league, &b.name)),
        }
    });
    slides
}

fn standing_zone(status: &TeamClassificationStatus) -> Zone {
    match status {
        TeamClassificationStatus::Qualified => Zone::Qualif,
        TeamClassificationStatus::Barrage => Zone::Barrage,
        TeamClassificationStatus::Relegated => Zone::Releg,
        TeamClassificationStatus::Safe => Zone::Safe,
    }
}

fn standing_row(t: &palet_shared::ChampionshipTeam, clubs: &[Club]) -> StandingRow {
    let (club, abbr) = team_label(clubs, &t.team_id);
    StandingRow {
        position: t.position,
        club,
        abbr,
        played: t.stats.matches,
        wins: t.stats.wins,
        losses: t.stats.losses,
        diff: t.stats.diff,
        points: t.stats.points,
        form: t.form.clone(),
        zone: standing_zone(&t.status),
    }
}

/// Divisions for the home tabs as `(name, league)` pairs, in tab order.
///
/// All dynamic divisions registered in the federal space win (they are
/// already ordered by `position`, across every league); otherwise fall back
/// to the championship's own divisions, then to whatever divisions exist in
/// the classification.
fn resolve_divisions(
    db_divisions: &[Division],
    championship: Option<&Championship>,
    classification: &[ChampionshipClassification],
    league_names: &HashMap<Uuid, String>,
) -> Vec<(String, String)> {
    if !db_divisions.is_empty() {
        return db_divisions
            .iter()
            .map(|d| {
                (
                    d.name.clone(),
                    league_name(league_names, &d.league_id).to_string(),
                )
            })
            .collect();
    }
    let league = championship
        .map(|c| league_name(league_names, &c.league_id).to_string())
        .unwrap_or_default();
    if let Some(c) = championship {
        if !c.divisions.is_empty() {
            return c
                .divisions
                .iter()
                .map(|n| (n.clone(), league.clone()))
                .collect();
        }
    }
    classification
        .iter()
        .map(|c| (c.division.clone(), league.clone()))
        .collect()
}

/// Tab label per division: the name alone, or `name (league)` when several
/// leagues share the same division name (keeps tabs distinguishable).
fn division_labels(divisions: &[(String, String)]) -> Vec<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for (name, _) in divisions {
        *counts.entry(name.as_str()).or_default() += 1;
    }
    divisions
        .iter()
        .map(|(name, league)| {
            if counts[name.as_str()] > 1 {
                format!("{name} ({league})")
            } else {
                name.clone()
            }
        })
        .collect()
}

/// Build one tab per division (all leagues); the classification of a division
/// is looked up in its own league. A division without classification yet gets
/// an empty `rows` (the UI shows a placeholder).
fn build_tabs(
    divisions: &[(String, String)],
    classification_by_league: &HashMap<String, Vec<ChampionshipClassification>>,
    clubs: &[Club],
    championship: Option<&Championship>,
) -> (String, String, Vec<DivisionTab>) {
    let labels = division_labels(divisions);
    let tabs: Vec<DivisionTab> = divisions
        .iter()
        .zip(labels)
        .map(|((name, league), label)| {
            let classif = classification_by_league
                .get(league)
                .and_then(|cs| cs.iter().find(|c| &c.division == name));
            DivisionTab {
                name: name.clone(),
                league: league.clone(),
                label,
                journee: classif.map(|c| c.journee),
                rows: classif
                    .map(|c| {
                        c.teams
                            .iter()
                            .take(6)
                            .map(|t| standing_row(t, clubs))
                            .collect()
                    })
                    .unwrap_or_default(),
            }
        })
        .collect();

    let title = championship
        .map(|c| c.name.to_uppercase())
        .unwrap_or_else(|| "CHAMPIONNAT".to_string());
    let journee = tabs
        .iter()
        .find_map(|t| t.journee)
        .or_else(|| championship.and_then(|c| c.current_journee));
    let subtitle = match journee {
        Some(j) => format!("Classement après {j} journées"),
        None => "Classement de la saison".to_string(),
    };

    (title, subtitle, tabs)
}

fn build_events(scheduled: &[Match], clubs: &[Club]) -> Vec<EventCard> {
    scheduled
        .iter()
        .take(3)
        .map(|m| {
            let (name1, _) = team_label(clubs, &m.team1_id);
            let (name2, _) = team_label(clubs, &m.team2_id);
            let (tag, tone, action, href) = match m.competition_type {
                CompetitionType::Championship => (
                    "CHAMPIONNAT",
                    EventTone::Championship,
                    "Voir le championnat",
                    "/championnats",
                ),
                CompetitionType::Tournament => {
                    ("TOURNOI", EventTone::Open, "Voir les tournois", "/tournois")
                }
                CompetitionType::Cup => (
                    "COUPE",
                    EventTone::Federal,
                    "Voir les matchs",
                    "/championnats",
                ),
                CompetitionType::Friendly => (
                    "MATCH AMICAL",
                    EventTone::Federal,
                    "Voir les matchs",
                    "/championnats",
                ),
            };
            let mut details = Vec::new();
            if let Some(j) = m.journee {
                details.push(format!("Journée {j}"));
            }
            if let Some(best_of) = m.best_of {
                details.push(format!("{best_of} manches maximum"));
            }
            if let Some(round) = &m.round {
                details.push(round.clone());
            }
            EventCard {
                tone,
                tag: tag.to_string(),
                title: format!("{name1} vs {name2}"),
                pill: "À VENIR".to_string(),
                date: format_match_datetime(m),
                location: m
                    .location
                    .clone()
                    .unwrap_or_else(|| "Lieu à confirmer".to_string()),
                details,
                action: action.to_string(),
                href: href.to_string(),
            }
        })
        .collect()
}

fn build_top(tabs: &[DivisionTab]) -> Vec<TopCard> {
    let accents = [Accent::Gold, Accent::Green, Accent::Amber];
    let badges = ["Leader", "Dauphin", "Troisième"];
    let kinds = [BadgeKind::Mvp, BadgeKind::TopScorer, BadgeKind::Revelation];

    // Podium of the first division that has a classification.
    let rows: &[StandingRow] = tabs
        .iter()
        .find(|t| !t.rows.is_empty())
        .or(tabs.first())
        .map(|t| t.rows.as_slice())
        .unwrap_or(&[]);

    rows.iter()
        .take(3)
        .enumerate()
        .map(|(i, row)| {
            let played = row.played.max(1);
            TopCard {
                accent: accents[i.min(2)],
                initials: row.abbr.clone(),
                name: row.club.clone(),
                club: format!("{} points au classement", row.points),
                badge: badges[i.min(2)].to_string(),
                badge_kind: kinds[i.min(2)],
                stats: vec![
                    ("Matchs joués".to_string(), row.played.to_string()),
                    (
                        "Victoires".to_string(),
                        format!("{} ({} % de réussite)", row.wins, (row.wins * 100) / played),
                    ),
                    ("Différence de points".to_string(), format_score(row.diff)),
                ],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
