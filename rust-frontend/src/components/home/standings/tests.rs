use super::*;

fn tab(name: &str, rows: Vec<StandingRow>) -> DivisionTab {
    tab_in(name, "Deux-Sèvres", name, rows)
}

fn tab_in(name: &str, league: &str, label: &str, rows: Vec<StandingRow>) -> DivisionTab {
    DivisionTab {
        name: name.to_string(),
        league: league.to_string(),
        label: label.to_string(),
        journee: Some(7),
        rows,
    }
}

fn row(club: &str) -> StandingRow {
    StandingRow {
        position: 1,
        club: club.to_string(),
        abbr: "LP".to_string(),
        played: 6,
        wins: 5,
        losses: 1,
        diff: 17,
        points: 15,
        form: vec![MatchResult::Win],
        zone: Zone::Qualif,
    }
}

fn render(active: &str, tabs: Vec<DivisionTab>) -> String {
    #[component]
    fn TestApp(active: String, tabs: Vec<DivisionTab>) -> Element {
        rsx! {
            Standings {
                title: "Championnat Deux-Sèvres".to_string(),
                subtitle: "Classement après 7 journées".to_string(),
                tabs,
                active,
                on_select: move |_| {},
            }
        }
    }
    let mut dom = VirtualDom::new_with_props(
        TestApp,
        TestAppProps {
            active: active.to_string(),
            tabs,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn rend_un_onglet_par_division() {
    let html = render(
        "D1",
        vec![
            tab("D1", vec![row("Luçon")]),
            tab("D2", vec![]),
            tab("D3", vec![]),
        ],
    );

    assert!(html.contains("pv-tabs"), "got: {html}");
    assert!(html.contains(">D1<"), "onglet D1 manquant: {html}");
    assert!(html.contains(">D2<"), "onglet D2 manquant: {html}");
    assert!(html.contains(">D3<"), "onglet D3 manquant: {html}");
    // D1 actif: un seul onglet a la classe active, et son tableau est rendu.
    assert_eq!(html.matches("pv-tab active").count(), 1, "got: {html}");
    assert!(html.contains("pv-table"), "tableau manquant: {html}");
    assert!(
        html.contains("Luçon"),
        "ligne du classement manquante: {html}"
    );
}

#[test]
fn onglet_sans_classement_affiche_un_placeholder() {
    let html = render("D2", vec![tab("D1", vec![row("Luçon")]), tab("D2", vec![])]);

    assert!(html.contains("pv-tab active"), "got: {html}");
    assert!(
        html.contains("sera disponible dès la première journée"),
        "placeholder manquant: {html}"
    );
    assert!(!html.contains("pv-table"), "pas de tableau attendu: {html}");
}

#[test]
fn aucune_division_affiche_un_message() {
    let html = render("", vec![]);

    assert!(html.contains("Aucune division configurée"), "got: {html}");
    assert!(!html.contains("pv-tabs"), "got: {html}");
}

#[test]
fn rend_un_onglet_par_division_de_toutes_les_ligues() {
    let html = render(
        "D1 (Vendée)",
        vec![
            tab_in("D1", "Deux-Sèvres", "D1 (Deux-Sèvres)", vec![row("Luçon")]),
            tab_in("D1", "Vendée", "D1 (Vendée)", vec![row("Challans")]),
        ],
    );

    // Deux onglets "D1" de ligues différentes, désambiguïsés par le label.
    assert!(html.contains(">D1 (Deux-Sèvres)<"), "got: {html}");
    assert!(html.contains(">D1 (Vendée)<"), "got: {html}");
    assert_eq!(html.matches("pv-tab active").count(), 1, "got: {html}");
    // L'onglet actif est le D1 Vendée: son classement est rendu.
    assert!(html.contains("Challans"), "got: {html}");
    assert!(!html.contains("Luçon"), "got: {html}");
}
