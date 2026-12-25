use super::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn FeedbackSuccess() -> Element {
    rsx! {
        div {
            Feedback { feedback: Some((true, "Division créée".to_string())) }
        }
    }
}

#[component]
fn FeedbackError() -> Element {
    rsx! {
        div {
            Feedback { feedback: Some((false, "Erreur API".to_string())) }
        }
    }
}

#[component]
fn FeedbackNone() -> Element {
    rsx! {
        div {
            Feedback { feedback: None }
        }
    }
}

#[component]
fn RowActionsDefault() -> Element {
    rsx! {
        table {
            tr {
                RowActions {
                    on_edit: move |_| {},
                    on_delete: move |_| {},
                }
            }
        }
    }
}

#[component]
fn RowActionsBusy() -> Element {
    rsx! {
        table {
            tr {
                RowActions {
                    on_edit: move |_| {},
                    on_delete: move |_| {},
                    busy: true,
                }
            }
        }
    }
}

/// Cas `UsersPanel` : compte protégé (libellé « Protégé », boutons désactivés).
#[component]
fn RowActionsProtected() -> Element {
    rsx! {
        table {
            tr {
                RowActions {
                    on_edit: move |_| {},
                    on_delete: move |_| {},
                    edit_disabled: true,
                    delete_disabled: true,
                    edit_label: "Protégé".to_string(),
                }
            }
        }
    }
}

#[test]
fn feedback_succes_rend_un_paragraphe_page_sub() {
    let html = render(FeedbackSuccess);
    assert!(
        html.contains("class=\"page-sub\""),
        "le succès doit utiliser la classe page-sub, got: {html}"
    );
    assert!(
        html.contains("Division créée"),
        "le message doit être rendu, got: {html}"
    );
    assert!(
        !html.contains("page-error"),
        "le succès ne doit pas rendre page-error, got: {html}"
    );
}

#[test]
fn feedback_erreur_rend_un_paragraphe_page_error() {
    let html = render(FeedbackError);
    assert!(
        html.contains("class=\"page-error\""),
        "l'erreur doit utiliser la classe page-error, got: {html}"
    );
    assert!(html.contains("Erreur API"), "got: {html}");
    assert!(!html.contains("page-sub"), "got: {html}");
}

#[test]
fn feedback_absent_ne_rend_rien() {
    let html = render(FeedbackNone);
    assert!(
        !html.contains("page-sub") && !html.contains("page-error"),
        "sans feedback aucun paragraphe ne doit être rendu, got: {html}"
    );
}

#[test]
fn row_actions_rend_les_deux_boutons_dans_un_td() {
    let html = render(RowActionsDefault);
    assert!(
        html.contains("class=\"whitespace-nowrap\""),
        "le td doit porter la classe whitespace-nowrap, got: {html}"
    );
    assert!(html.contains("Modifier"), "got: {html}");
    assert!(html.contains("Supprimer"), "got: {html}");
    assert!(
        html.contains("bg-transparent"),
        "le bouton Modifier doit être ghost, got: {html}"
    );
    assert!(
        html.contains("bg-red-600"),
        "le bouton Supprimer doit être danger, got: {html}"
    );
    assert!(
        !html.contains("disabled="),
        "aucun bouton ne doit être désactivé par défaut, got: {html}"
    );
}

#[test]
fn row_actions_busy_desactive_supprimer() {
    let html = render(RowActionsBusy);
    assert!(
        html.contains("disabled=true"),
        "le bouton Supprimer doit être désactivé quand busy, got: {html}"
    );
}

#[test]
fn row_actions_protege_rend_le_libelle_et_les_etats_desactives() {
    let html = render(RowActionsProtected);
    assert!(html.contains("Protégé"), "got: {html}");
    assert!(
        !html.contains(">Modifier<"),
        "le libellé par défaut ne doit pas apparaître, got: {html}"
    );
    // Deux boutons désactivés (Modifier protégé + Supprimer protégé).
    let disabled_count = html.matches("disabled=true").count();
    assert_eq!(
        disabled_count, 2,
        "les deux boutons doivent être désactivés, got: {html}"
    );
}
