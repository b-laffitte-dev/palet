//! Espace super admin (`/admin`, garde de route `SuperAdmin`) : CRUD complet
//! sur tous les objets métier de l'application — utilisateurs (tous rôles),
//! clubs, fédérations, divisions, joueurs, équipes, compétitions (tournois),
//! championnats, matchs et actualités — via les endpoints `/admin/*`.

use crate::components::admin::champions_panel::ChampionsPanel;
use crate::components::admin::clubs_panel::ClubsPanel;
use crate::components::admin::competitions_panel::CompetitionsPanel;
use crate::components::admin::divisions_panel::DivisionsPanel;
use crate::components::admin::federations_panel::FederationsPanel;
use crate::components::admin::matchs_panel::MatchsPanel;
use crate::components::admin::news_panel::NewsPanel;
use crate::components::admin::players_panel::PlayersPanel;
use crate::components::admin::teams_panel::TeamsPanel;
use crate::components::admin::users_panel::UsersPanel;
use crate::components::layout::Layout;
use crate::hooks::use_auth::use_auth;
use crate::utils::labels::is_super_admin;
use dioxus::prelude::*;

/// Onglets de l'espace super admin (un panel CRUD par objet métier).
#[derive(Clone, Copy, PartialEq, Eq)]
enum AdminTab {
    Users,
    Clubs,
    Federations,
    Divisions,
    Players,
    Teams,
    Competitions,
    Championships,
    Matchs,
    News,
}

impl AdminTab {
    const ALL: [(AdminTab, &str); 10] = [
        (AdminTab::Users, "Utilisateurs"),
        (AdminTab::Clubs, "Clubs"),
        (AdminTab::Federations, "Fédérations"),
        (AdminTab::Divisions, "Divisions"),
        (AdminTab::Players, "Joueurs"),
        (AdminTab::Teams, "Équipes"),
        (AdminTab::Competitions, "Tournois"),
        (AdminTab::Championships, "Championnats"),
        (AdminTab::Matchs, "Matchs"),
        (AdminTab::News, "Actualités"),
    ];
}

/// Page d'administration super admin : onglets + panel CRUD de l'onglet actif.
#[component]
pub fn Admin() -> Element {
    let auth = use_auth();
    let user = auth.read().user.clone();
    let allowed = user.as_ref().is_some_and(|u| is_super_admin(&u.role));
    let self_id = user.as_ref().map(|u| u.id);
    let organizer_id = user.as_ref().map(|u| u.id).unwrap_or_default();

    let mut tab = use_signal(|| AdminTab::Users);

    if !allowed {
        return rsx! {
            Layout {
                main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                    div { class: "max-w-7xl mx-auto",
                        h1 { class: "page-title", "Administration" }
                        if user.is_none() {
                            p { class: "page-sub", "Vous devez être connecté avec un compte super admin." }
                            Link { to: "/connexion", class: "badge", "Se connecter" }
                        } else {
                            p { class: "page-sub", "Cet espace est réservé au super admin (CRUD de tous les objets métier)." }
                        }
                    }
                }
            }
        };
    }

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "max-w-7xl mx-auto",
                    h1 { class: "page-title", "Administration" }
                    p { class: "page-sub",
                        "Espace super admin : ajout, modification, lecture et suppression de tous les objets métier de l'application."
                    }

                    nav { class: "flex flex-wrap gap-2 mb-6",
                        for (t, label) in AdminTab::ALL {
                            button {
                                key: "{label}",
                                class: if tab() == t { "badge orange" } else { "badge" },
                                onclick: move |_| tab.set(t),
                                "{label}"
                            }
                        }
                    }

                    match tab() {
                        AdminTab::Users => rsx! { UsersPanel { self_id } },
                        AdminTab::Clubs => rsx! { ClubsPanel {} },
                        AdminTab::Federations => rsx! { FederationsPanel {} },
                        AdminTab::Divisions => rsx! { DivisionsPanel {} },
                        AdminTab::Players => rsx! { PlayersPanel {} },
                        AdminTab::Teams => rsx! { TeamsPanel {} },
                        AdminTab::Competitions => rsx! { CompetitionsPanel { organizer_id } },
                        AdminTab::Championships => rsx! { ChampionsPanel { organizer_id } },
                        AdminTab::Matchs => rsx! { MatchsPanel {} },
                        AdminTab::News => rsx! { NewsPanel {} },
                    }
                }
            }
        }
    }
}
