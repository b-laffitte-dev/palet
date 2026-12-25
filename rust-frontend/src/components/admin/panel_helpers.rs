//! Helpers partagés par les panels admin (`*_panel.rs`).
//!
//! Ces helpers factorisent le squelette commun aux dix panels sans changer
//! ni le HTML rendu, ni les libellés, ni les comportements :
//!
//! - [`Feedback`] : message de retour d'une action (succès / erreur) ;
//! - [`RowActions`] : boutons « Modifier » / « Supprimer » d'une ligne ;
//! - [`spawn_action`] : lance une action async en gérant le trio partagé
//!   `busy` / `feedback` / `version`.
//!
//! La lecture des resources de liste se fait via [`crate::components::layout::read_list`].

use crate::components::common::{Button, ButtonSize, ButtonVariant};
use dioxus::prelude::*;
use std::future::Future;

/// Message de retour d'une action d'un panel.
///
/// Rend le bloc autrefois dupliqué dans chaque panel : `p.page-sub` en cas
/// de succès, `p.page-error` en cas d'erreur, rien quand `feedback` vaut
/// `None`.
#[component]
pub fn Feedback(feedback: Option<(bool, String)>) -> Element {
    rsx! {
        if let Some((ok, msg)) = feedback {
            p { class: if ok { "page-sub" } else { "page-error" }, "{msg}" }
        }
    }
}

/// Actions d'une ligne de table d'un panel : « Modifier » (ghost) et
/// « Supprimer » (danger) dans un `td.whitespace-nowrap`.
///
/// - `busy` désactive « Supprimer » pendant qu'une action est en cours ;
/// - `edit_disabled` / `delete_disabled` couvrent les cas spécifiques
///   (ex. compte protégé dans `UsersPanel`) ;
/// - `edit_label` remplace « Modifier » (ex. « Protégé »).
#[component]
pub fn RowActions(
    on_edit: EventHandler<MouseEvent>,
    on_delete: EventHandler<MouseEvent>,
    #[props(default = false)] busy: bool,
    #[props(default = false)] edit_disabled: bool,
    #[props(default = false)] delete_disabled: bool,
    #[props(default = "Modifier".to_string())] edit_label: String,
) -> Element {
    rsx! {
        td { class: "whitespace-nowrap",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::S,
                disabled: edit_disabled,
                onclick: on_edit,
                "{edit_label}"
            }
            Button {
                variant: ButtonVariant::Danger,
                size: ButtonSize::S,
                disabled: busy || delete_disabled,
                onclick: on_delete,
                "Supprimer"
            }
        }
    }
}

/// Lance une action async d'un panel en gérant le trio partagé
/// `busy` / `feedback` / `version` :
///
/// 1. `busy` passe à `true` pendant toute l'action ;
/// 2. le résultat alimente `feedback` : `(true, message)` en cas de succès,
///    `(false, erreur)` sinon ;
/// 3. `on_success` est appelé après la publication du message de succès
///    (ex. réinitialiser le formulaire ; passer `|| {}` s'il n'y a rien
///    à faire, cas des suppressions) ;
/// 4. `version` est incrémenté (ce qui recharge la resource du panel) et
///    `busy` repasse à `false`.
///
/// L'action elle-même peut commencer par `feedback.set(None)` pour effacer
/// le message précédent (cas des soumissions de formulaire).
pub fn spawn_action(
    mut busy: Signal<bool>,
    mut feedback: Signal<Option<(bool, String)>>,
    mut version: Signal<u32>,
    action: impl Future<Output = Result<String, String>> + 'static,
    on_success: impl FnOnce() + 'static,
) {
    spawn(async move {
        busy.set(true);
        match action.await {
            Ok(msg) => {
                feedback.set(Some((true, msg)));
                on_success();
            }
            Err(e) => feedback.set(Some((false, e))),
        }
        version.set(version() + 1);
        busy.set(false);
    });
}

#[cfg(test)]
mod tests;
