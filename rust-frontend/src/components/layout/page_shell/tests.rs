//! Tests SSR des états de page sans dépendance de contexte
//! (`Loading`, `ErrorState`, `EmptyState`). `PageShell` et `AccessDenied`
//! rendent `Layout` (contexte routeur + auth) : ils ne sont pas rendus ici.

use super::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn LoadingApp() -> Element {
    rsx! {
        div {
            Loading {}
        }
    }
}

#[component]
fn ErrorDefaultApp() -> Element {
    rsx! {
        div {
            ErrorState { error: "boom".to_string() }
        }
    }
}

#[component]
fn ErrorPrefixedApp() -> Element {
    rsx! {
        div {
            ErrorState {
                error: "boom".to_string(),
                prefix: "Match introuvable".to_string(),
            }
        }
    }
}

#[component]
fn EmptyApp() -> Element {
    rsx! {
        div {
            EmptyState { message: "Aucun club ne correspond.".to_string() }
        }
    }
}

#[test]
fn loading_rend_chargement_en_page_empty() {
    let html = render(LoadingApp);
    assert!(
        html.contains("class=\"page-empty\""),
        "Loading doit utiliser page-empty, got: {html}"
    );
    assert!(html.contains("Chargement…"), "got: {html}");
}

#[test]
fn error_state_defaut_rend_erreur_prefixee() {
    let html = render(ErrorDefaultApp);
    assert!(
        html.contains("class=\"page-error\""),
        "ErrorState doit utiliser page-error, got: {html}"
    );
    assert!(
        html.contains("Erreur : boom"),
        "le message doit être « Erreur : … », got: {html}"
    );
}

#[test]
fn error_state_prefixe_personnalise() {
    let html = render(ErrorPrefixedApp);
    assert!(
        html.contains("Match introuvable : boom"),
        "le préfixe personnalisé doit être respecté, got: {html}"
    );
}

#[test]
fn empty_state_rend_le_message_en_page_empty() {
    let html = render(EmptyApp);
    assert!(
        html.contains("class=\"page-empty\""),
        "EmptyState doit utiliser page-empty, got: {html}"
    );
    assert!(html.contains("Aucun club ne correspond."), "got: {html}");
}
