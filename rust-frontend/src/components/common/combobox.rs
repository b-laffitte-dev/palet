//! Combobox avec recherche : sélectionner une valeur parmi une liste
//! longue (ex. un club) via un champ texte filtrant + liste déroulante.

use dioxus::prelude::*;

/// Une option de la combobox : `value` (identifiant soumis) + `label` (affiché).
#[derive(Debug, Clone, PartialEq)]
pub struct ComboOption {
    pub value: String,
    pub label: String,
}

/// Filtre les options dont le label contient `query` (insensible à la casse
/// et aux espaces). Une recherche vide retourne toutes les options.
#[must_use]
pub fn filter_options(options: &[ComboOption], query: &str) -> Vec<ComboOption> {
    let q = query.trim().to_lowercase();
    options
        .iter()
        .filter(|o| q.is_empty() || o.label.to_lowercase().contains(&q))
        .cloned()
        .collect()
}

/// Combobox avec champ de recherche.
///
/// - `value` : valeur sélectionnée (`""` = aucune sélection).
/// - `on_change` : appelé avec la `value` de l'option choisie (`""` si « aucun »).
/// - `allow_empty` : ajoute une option « — aucun — » qui remet la valeur à `""`.
/// - `placeholder` : texte affiché quand aucune sélection.
#[component]
pub fn Combobox(
    options: Vec<ComboOption>,
    #[props(default = String::new())] value: String,
    #[props(default)] on_change: EventHandler<String>,
    #[props(default = "Rechercher…".to_string())] placeholder: String,
    #[props(default = false)] allow_empty: bool,
) -> Element {
    let mut query = use_signal(String::new);
    let mut open = use_signal(|| false);

    // Label affiché dans l'input : celui de la valeur sélectionnée quand la
    // liste est fermée, la recherche en cours quand elle est ouverte.
    let selected_label = options
        .iter()
        .find(|o| o.value == value)
        .map(|o| o.label.clone())
        .unwrap_or_default();
    let display = if open() {
        query().clone()
    } else {
        selected_label.clone()
    };

    let filtered = filter_options(&options, &query());
    let empty_label = allow_empty;

    rsx! {
        div { class: "combobox",
            input {
                class: "page-input w-full",
                r#type: "text",
                value: "{display}",
                placeholder: "{placeholder}",
                onfocus: move |_| {
                    query.set(String::new());
                    open.set(true);
                },
                oninput: move |e| {
                    query.set(e.value());
                    open.set(true);
                },
                onblur: move |_| open.set(false),
            }
            if open() {
                ul { class: "combobox-list",
                    if empty_label {
                        li {
                            class: "combobox-option",
                            // onmousedown + prevent_default : la sélection est
                            // posée avant le blur de l'input.
                            onmousedown: move |e| {
                                e.prevent_default();
                                on_change.call(String::new());
                                query.set(String::new());
                                open.set(false);
                            },
                            "— aucun —"
                        }
                    }
                    for o in filtered.clone() {
                        li {
                            key: "{o.value}",
                            class: "combobox-option",
                            onmousedown: move |e| {
                                e.prevent_default();
                                on_change.call(o.value.clone());
                                query.set(String::new());
                                open.set(false);
                            },
                            "{o.label}"
                        }
                    }
                    if filtered.is_empty() {
                        li { class: "combobox-empty", "Aucun résultat" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Vec<ComboOption> {
        vec![
            ComboOption {
                value: "1".into(),
                label: "La Roche-sur-Yon PC".into(),
            },
            ComboOption {
                value: "2".into(),
                label: "Niort Palet Club".into(),
            },
            ComboOption {
                value: "3".into(),
                label: "Bressuire ASPTT".into(),
            },
        ]
    }

    #[test]
    fn filtre_insensible_a_la_casse_et_aux_espaces() {
        let opts = options();
        assert_eq!(filter_options(&opts, "  niort ").len(), 1);
        assert_eq!(filter_options(&opts, "PALET").len(), 1);
        assert_eq!(filter_options(&opts, "a").len(), 3);
        assert_eq!(filter_options(&opts, "").len(), 3);
        assert_eq!(filter_options(&opts, "   ").len(), 3);
        assert!(filter_options(&opts, "zzz").is_empty());
    }
}
