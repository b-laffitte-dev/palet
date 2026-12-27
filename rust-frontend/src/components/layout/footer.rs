//! Footer component for Palet Vendéen

use crate::utils::format::year_of;
use dioxus::prelude::*;
use time::OffsetDateTime;

/// Footer component
#[component]
pub fn Footer() -> Element {
    let year = year_of(&OffsetDateTime::now_utc());
    rsx! {
        footer { class: "bg-brand-green-900/80 border-t border-brand-green-800",
            div { class: "max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8",
                div { class: "flex flex-col md:flex-row justify-between items-center",
                    div { class: "mb-4 md:mb-0",
                        p { class: "text-brand-green-200 text-sm",
                            "© {year} CDSMR 79 — Palet en Deux-Sèvres. Tous droits réservés."
                        }
                    }
                    div { class: "flex flex-wrap justify-center items-center gap-x-2 gap-y-2",
                        a {
                            class: "text-brand-green-200 hover:text-white transition-colors text-sm",
                            href: "/mentions-legales",
                            "Mentions légales"
                        }
                        span { class: "text-brand-green-400 text-sm select-none", "|" }
                        a {
                            class: "text-brand-green-200 hover:text-white transition-colors text-sm",
                            href: "/contact",
                            "Contact"
                        }
                        span { class: "text-brand-green-400 text-sm select-none", "|" }
                        a {
                            class: "text-brand-green-200 hover:text-white transition-colors text-sm",
                            href: "https://www.gestaffil.org/",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Gestaffil"
                        }
                        span { class: "text-brand-green-400 text-sm select-none", "|" }
                        a {
                            class: "text-brand-green-200 hover:text-white transition-colors text-sm",
                            href: "https://www.le-palet.com/",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "le-palet.com"
                        }
                        span { class: "text-brand-green-400 text-sm select-none", "|" }
                        a {
                            class: "text-brand-green-200 hover:text-white transition-colors text-sm",
                            href: "https://github.com/b-laffitte-dev/palet",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "GitHub"
                        }
                    }
                }
            }
        }
    }
}
