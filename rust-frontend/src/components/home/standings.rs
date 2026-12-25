//! Championship standings section with one tab per division.
//!
//! Divisions are dynamic: `tabs` is built from ALL the divisions registered
//! in the federal space (via `GET /divisions`, every league), each tab
//! showing the classification of its division.

use super::model::{DivisionTab, StandingRow, Zone};
use dioxus::prelude::*;
use palet_shared::MatchResult;

#[component]
pub fn Standings(
    title: String,
    subtitle: String,
    tabs: Vec<DivisionTab>,
    active: String,
    on_select: EventHandler<String>,
) -> Element {
    // Fall back to the first tab when `active` matches none (initial load).
    let current = tabs
        .iter()
        .find(|t| t.label == active)
        .or_else(|| tabs.first())
        .cloned();

    rsx! {
        section { class: "pv-section",
            div { class: "pv-container",
                div { class: "pv-section-head",
                    h2 { class: "pv-section-title", "{title}" }
                    span { class: "pv-section-sub", "{subtitle}" }
                    Link { to: "/championnats", class: "pv-section-link", "Tout le classement →" }
                }
                if tabs.is_empty() {
                    p { class: "pv-empty", "Aucune division configurée pour le moment." }
                } else {
                    div { class: "pv-tabs", role: "tablist",
                        for tab in &tabs {
                            TabButton {
                                key: "{tab.league}::{tab.name}",
                                name: tab.label.clone(),
                                active: current.as_ref().is_some_and(|c| c.label == tab.label),
                                on_select: on_select,
                            }
                        }
                    }
                    match &current {
                        Some(tab) if !tab.rows.is_empty() => rsx! {
                            StandingsTable { rows: tab.rows.clone() }
                        },
                        Some(_) => rsx! {
                            p { class: "pv-empty", "Le classement de cette division sera disponible dès la première journée." }
                        },
                        None => rsx! {},
                    }
                }
            }
        }
    }
}

#[component]
fn TabButton(name: String, active: bool, on_select: EventHandler<String>) -> Element {
    let tab_class = if active { "pv-tab active" } else { "pv-tab" };
    let label = name.clone();
    rsx! {
        button {
            class: "{tab_class}",
            role: "tab",
            aria_selected: "{active}",
            onclick: move |_| on_select.call(label.clone()),
            "{name}"
        }
    }
}

#[component]
fn StandingsTable(rows: Vec<StandingRow>) -> Element {
    rsx! {
        div { class: "pv-table-wrap",
            table { class: "pv-table",
                thead {
                    tr {
                        th { class: "pv-th pos", "POS" }
                        th { class: "pv-th club", "CLUB" }
                        th { class: "pv-th num", "MJ" }
                        th { class: "pv-th num", "G" }
                        th { class: "pv-th num", "P" }
                        th { class: "pv-th num", "DIFF" }
                        th { class: "pv-th num", "PTS" }
                        th { class: "pv-th form", "FORME" }
                    }
                }
                tbody {
                    for (i, row) in rows.iter().enumerate() {
                        RowView { key: "{row.position}", row: row.clone(), alt: i % 2 == 0 }
                    }
                }
            }
        }
        div { class: "pv-legend",
            span { class: "pv-legend-item",
                span { class: "pv-legend-swatch qualif" }
                "Finale"
            }
            span { class: "pv-legend-item",
                span { class: "pv-legend-swatch barrage" }
                "Barrage"
            }
            span { class: "pv-legend-item",
                span { class: "pv-legend-swatch releg" }
                "Descente D2"
            }
        }
    }
}

#[component]
fn RowView(row: StandingRow, alt: bool) -> Element {
    let zone_class = match row.zone {
        Zone::Qualif => "pv-row qualif",
        Zone::Barrage => "pv-row barrage",
        Zone::Releg => "pv-row releg",
        Zone::Safe => "pv-row",
    };
    let row_class = if alt && row.zone == Zone::Safe {
        format!("{zone_class} alt")
    } else {
        zone_class.to_string()
    };
    let diff = if row.diff >= 0 {
        format!("+{}", row.diff)
    } else {
        format!("{}", row.diff)
    };

    rsx! {
        tr { class: "{row_class}",
            td { class: "pv-td pos", "{row.position}" }
            td { class: "pv-td club",
                span { class: "pv-club-logo", "{row.abbr}" }
                span { class: "pv-club-name", "{row.club}" }
            }
            td { class: "pv-td num", "{row.played}" }
            td { class: "pv-td num", "{row.wins}" }
            td { class: "pv-td num", "{row.losses}" }
            td { class: "pv-td num", "{diff}" }
            td { class: "pv-td num pts", "{row.points}" }
            td { class: "pv-td form",
                div { class: "pv-form",
                    for result in &row.form {
                        span {
                            class: match result {
                                MatchResult::Win => "pv-form-badge win",
                                MatchResult::Draw => "pv-form-badge draw",
                                MatchResult::Loss => "pv-form-badge loss",
                            },
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
