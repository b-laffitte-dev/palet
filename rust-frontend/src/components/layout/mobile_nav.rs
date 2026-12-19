//! Mobile navigation component for Palet Vendéen

use crate::hooks::use_auth::use_auth;
use crate::utils::labels::is_super_admin;
use dioxus::prelude::*;

/// Mobile navigation component
///
/// Un visiteur non connecté ne voit que la fédération et les actualités.
#[component]
pub fn MobileNav() -> Element {
    let connected = use_auth().read().is_authenticated();
    rsx! {
        nav { class: "md:hidden fixed bottom-0 left-0 right-0 bg-brand-green-900/90 backdrop-blur-sm border-t border-brand-green-800 z-50",
            div { class: "flex justify-around items-center h-16",
                if !connected {
                    Link { to: "/federation", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M3 21h18M5 21V7l7-4 7 4v14M9 21v-6h6v6M9 10h.01M15 10h.01" }
                        }
                        span { class: "text-xs", "Fédération" }
                    }
                    Link { to: "/actualites", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 20H5a2 2 0 01-2-2V6a2 2 0 012-2h10a2 2 0 012 2v1m2 13a2 2 0 11-4 0 2 2 0 014 0zM9 10h6" }
                        }
                        span { class: "text-xs", "Blog" }
                    }
                }
                if connected {
                    Link { to: "/", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" }
                        }
                        span { class: "text-xs", "Accueil" }
                    }
                    Link { to: "/clubs", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16m14 0h2m-2 0h-5m-9 0H3m2 0h5M9 7h1m-1 4h1m4-4h1m-1 4h1m-5 10v-5a1 1 0 011-1h2a1 1 0 011 1v5m-4 0h4" }
                        }
                        span { class: "text-xs", "Clubs" }
                    }
                    Link { to: "/tournois", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" }
                        }
                        span { class: "text-xs", "Tournois" }
                    }
                    Link { to: "/joueurs", class: "flex flex-col items-center text-brand-green-200 hover:text-white transition-colors",
                        svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" }
                        }
                        span { class: "text-xs", "Joueurs" }
                    }
                    {
                        let auth = use_auth();
                        let user = auth.read().user.clone();
                        let super_admin = user.as_ref().is_some_and(|u| is_super_admin(&u.role));
                        rsx! {
                            if super_admin {
                                Link { to: "/admin", class: "flex flex-col items-center text-brand-orange-300 hover:text-white transition-colors",
                                    svg { class: "w-6 h-6 mb-1", xmlns: "http://www.w3.org/2000/svg", fill: "none", view_box: "0 0 24 24", stroke: "currentColor",
                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" }
                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z" }
                                    }
                                    span { class: "text-xs", "Admin" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
