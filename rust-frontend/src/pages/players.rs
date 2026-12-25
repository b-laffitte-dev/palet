//! Page liste des joueurs — GET /joueurs?q=&category=

use crate::components::layout::{EmptyState, ErrorState, Loading, PageShell};
use crate::services::api::ApiService;
use dioxus::prelude::*;

#[component]
pub fn Joueurs() -> Element {
    let api = ApiService::new();
    let mut q = use_signal(String::new);
    let mut category = use_signal(|| Option::<String>::None);

    let players = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let q = q.read().clone();
            let cat = category.read().clone();
            async move {
                api.get_joueurs(
                    if q.is_empty() { None } else { Some(q.as_str()) },
                    None,
                    cat.as_deref(),
                )
                .await
            }
        }
    });

    rsx! {
        PageShell {
            title: "Joueurs".to_string(),
            subtitle: "Tous les licenciés du palet en Deux-Sèvres.".to_string(),
            div { class: "page-filters",
                input {
                    class: "page-input",
                    r#type: "search",
                    placeholder: "Rechercher un joueur…",
                    value: "{q}",
                    oninput: move |evt: FormEvent| q.set(evt.value()),
                }
                select {
                    class: "page-input",
                    onchange: move |evt: FormEvent| {
                        let v = evt.value();
                        category.set(if v.is_empty() { None } else { Some(v) });
                    },
                    option { value: "", "Toutes catégories" }
                    option { value: "senior", "Senior" }
                    option { value: "veteran", "Vétéran" }
                    option { value: "junior", "Junior" }
                    option { value: "feminin", "Féminin" }
                }
            }
            match &*players.read() {
                Some(Ok(list)) if !list.is_empty() => rsx! {
                    p { class: "page-sub", "{list.len()} joueur(s)" }
                    div { class: "page-grid",
                        for p in list {
                            Link { to: "/joueurs/{p.id}", key: "{p.id}", class: "page-card",
                                h3 { "{p.full_name}" }
                                p { class: "muted", "{p.category} · {p.license_status:?} · {p.license_number}" }
                                p { class: "muted", "{p.age} ans — main {p.dominant_hand:?}" }
                            }
                        }
                    }
                },
                Some(Ok(_)) => rsx! { EmptyState { message: "Aucun joueur ne correspond.".to_string() } },
                Some(Err(e)) => rsx! { ErrorState { error: e.clone() } },
                None => rsx! { Loading {} },
            }
        }
    }
}
