use super::*;

fn slide(name: &str, league: &str, journee: i32, matches: Vec<CarouselMatch>) -> DivisionSlide {
    DivisionSlide {
        name: name.to_string(),
        league: league.to_string(),
        label: name.to_string(),
        journee: Some(journee),
        matches,
    }
}

fn card(team1: &str, team2: &str, status: &str, live: bool) -> CarouselMatch {
    CarouselMatch {
        id: Uuid::new_v4(),
        team1: team1.to_string(),
        team2: team2.to_string(),
        abbr1: "AA".to_string(),
        abbr2: "BB".to_string(),
        score1: Some(9),
        score2: Some(11),
        status_label: status.to_string(),
        live,
        finished: status == "TERMINÉ",
        meta: "Manche 3".to_string(),
        when: "Manche 3".to_string(),
        location: "Boulodrome".to_string(),
        date_label: "08/11/2026".to_string(),
        best_of: Some(13),
        manches: vec![],
        winner_name: None,
    }
}

fn render(slides: Vec<DivisionSlide>) -> String {
    #[component]
    fn TestApp(slides: Vec<DivisionSlide>) -> Element {
        rsx! {
            JourneeCarousel {
                slides,
                on_select: move |_: CarouselSelection| {},
            }
        }
    }
    let mut dom = VirtualDom::new_with_props(TestApp, TestAppProps { slides });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn clamp_index_reste_dans_les_bornes() {
    assert_eq!(clamp_index(0, 0), 0);
    assert_eq!(clamp_index(5, 0), 0);
    assert_eq!(clamp_index(0, 3), 0);
    assert_eq!(clamp_index(2, 3), 2);
    assert_eq!(clamp_index(9, 3), 2);
}

#[test]
fn rend_une_slide_par_division_avec_nav_et_dots() {
    let html = render(vec![
        slide(
            "D1",
            "Vendée",
            7,
            vec![card("Challans", "Herbiers", "EN DIRECT", true)],
        ),
        slide(
            "D2",
            "Deux-Sèvres",
            3,
            vec![card("Airvault", "Cerizay", "À VENIR", false)],
        ),
    ]);

    assert!(html.contains("pv-carousel"), "got: {html}");
    assert!(html.contains("Matchs par division"), "got: {html}");
    assert!(html.contains(">D1<"), "dot D1 manquant: {html}");
    assert!(html.contains(">D2<"), "dot D2 manquant: {html}");
    assert_eq!(html.matches("pv-dot").count(), 2, "got: {html}");
    assert_eq!(html.matches("pv-dot active").count(), 1, "got: {html}");
    assert!(
        html.contains("pv-carousel-btn"),
        "flèches manquantes: {html}"
    );
    assert!(html.contains("Journée 7"), "badge journée manquant: {html}");
    assert!(html.contains("EN DIRECT"), "statut live manquant: {html}");
    assert!(html.contains("9 — 11"), "score manquant: {html}");
    assert!(html.contains("Challans"), "équipe manquante: {html}");
    // La piste est positionnée sur la première slide.
    assert!(html.contains("translateX(-0%)"), "got: {html}");
    // Toutes les cartes sont des boutons cliquables.
    assert_eq!(html.matches("aria-pressed").count(), 2, "got: {html}");
}

#[test]
fn la_carte_du_premier_match_live_est_selectionnee_par_defaut() {
    let html = render(vec![
        slide(
            "D1",
            "Vendée",
            7,
            vec![card("Challans", "Herbiers", "À VENIR", false)],
        ),
        slide(
            "D2",
            "Deux-Sèvres",
            3,
            vec![card("Airvault", "Cerizay", "EN DIRECT", true)],
        ),
    ]);

    // Une seule carte sélectionnée : celle du match live (slide D2).
    assert_eq!(
        html.matches("pv-match-card selected").count(),
        1,
        "got: {html}"
    );
    assert_eq!(
        html.matches("aria-pressed=\"true\"").count(),
        1,
        "got: {html}"
    );
    // Plus de zone détail dans le carrousel : elle vit dans le hero.
    assert!(!html.contains("pv-carousel-detail"), "got: {html}");
}

#[test]
fn sans_match_live_la_premiere_carte_est_selectionnee() {
    let html = render(vec![slide(
        "D1",
        "Vendée",
        7,
        vec![card("Challans", "Herbiers", "À VENIR", false)],
    )]);

    assert_eq!(
        html.matches("pv-match-card selected").count(),
        1,
        "got: {html}"
    );
    assert!(html.contains("pv-match-card"), "got: {html}");
}

#[test]
fn une_seule_slide_cache_nav_et_dots() {
    let html = render(vec![slide(
        "D1",
        "Vendée",
        7,
        vec![card("A", "B", "À VENIR", false)],
    )]);

    assert!(!html.contains("pv-carousel-btn"), "pas de flèches: {html}");
    assert!(!html.contains("pv-dot"), "pas de dots: {html}");
    assert!(html.contains("pv-match-card"), "got: {html}");
}

#[test]
fn aucun_match_affiche_un_message() {
    let html = render(vec![]);

    assert!(
        html.contains("Aucun match sur les journées en cours"),
        "got: {html}"
    );
    assert!(!html.contains("pv-carousel-track"), "got: {html}");
}
