//! Main header: gold palet logo, brand, navigation, "S'inscrire" CTA

use crate::hooks::use_auth::use_auth;
use crate::utils::labels::is_super_admin;
use crate::utils::nav::{active_section, nav_links};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn SiteHeader() -> Element {
    // Section active déduite de la route courante (pages détail incluses).
    let section = active_section(&use_route::<Route>());
    // Un visiteur non connecté ne voit que la fédération et les actualités.
    let auth = use_auth();
    let connected = auth.read().is_authenticated();
    let user = auth.read().user.clone();
    let super_admin = user.as_ref().is_some_and(|u| is_super_admin(&u.role));
    let links = nav_links(connected);

    rsx! {
        header { class: "pv-header",
            div { class: "pv-container pv-header-inner",
                Link { to: "/", class: "pv-brand",
                    div { class: "pv-logo",
                        div { class: "pv-logo-inner",
                            div { class: "pv-logo-dot" }
                        }
                    }
                    div { class: "pv-brand-text",
                        span { class: "pv-brand-name", "PALET VENDÉEN" }
                        span { class: "pv-brand-sub", "LE SITE OFFICIEL — CHAMPIONNATS, CLUBS & TOURNOIS" }
                    }
                }
                nav { class: "pv-nav",
                    for &(label, href) in links {
                        Link {
                            to: href,
                            class: if section == href { "pv-nav-link active" } else { "pv-nav-link" },
                            "{label}"
                        }
                    }
                    // Espace super admin : lien visible dans la nav principale.
                    if super_admin {
                        Link {
                            to: "/admin",
                            class: if section == "/admin" { "pv-nav-link active" } else { "pv-nav-link" },
                            "Administration"
                        }
                    }
                }
                if !connected {
                    Link { to: "/inscription", class: "pv-btn-gold", "S'inscrire" }
                }
            }
        }
    }
}
