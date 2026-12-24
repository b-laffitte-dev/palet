//! Feuille de match officielle — Commission Deux-Sévrienne du Palet.
//!
//! Reprend le formulaire papier « Feuille de Match 2026-2027 » :
//! en-tête (championnat, division, date, journée, horaires), composition
//! des équipes (P-1 à P-6 par club), scores, signatures et remarques.
//!
//! - Consultation : tous les visiteurs (GET /matchs/{id}/feuille)
//! - Édition : officiels (fédération, super admin) via PUT /matchs/{id}/feuille

use crate::components::common::{team_name, Button, ButtonSize, ButtonVariant};
use crate::components::layout::Layout;
use crate::hooks::use_auth::use_auth;
use crate::services::api::ApiService;
use crate::utils::format::format_date_fr;
use crate::utils::labels::{is_match_official, match_status_label};
use dioxus::prelude::*;
use palet_shared::{Match, MatchSheet, MatchSheetPlayer, Player, Team, UpsertMatchSheetRequest};
use uuid::Uuid;

/// Nombre de postes joueur par équipe sur la feuille (P-1 à P-6).
const NB_POSTES: i32 = 6;

/// Tiret cadratin pour les valeurs manquantes (évite les souci de parsing rsx).
const DASH: &str = "–";

/// Crée un joueur vide pour un poste donné.
fn empty_player(position: i32) -> MatchSheetPlayer {
    MatchSheetPlayer {
        position,
        player_id: None,
        nom_prenom: String::new(),
        licence: None,
        jeune: false,
        points_marques: None,
        points_encaisses: None,
    }
}

/// Complète une liste de joueurs à 6 postes (P-1 à P-6).
fn normalize_players(players: &[MatchSheetPlayer]) -> Vec<MatchSheetPlayer> {
    let mut result: Vec<MatchSheetPlayer> = (1..=NB_POSTES).map(empty_player).collect();
    for p in players {
        if p.position >= 1 && p.position <= NB_POSTES {
            let idx = (p.position - 1) as usize;
            result[idx] = p.clone();
        }
    }
    result
}

/// Transforme une chaîne vide en None.
fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[component]
pub fn MatchSheetPage(id: String) -> Element {
    let api = ApiService::new();
    let auth = use_auth();
    let user = auth.read().user.clone();
    let can_edit = user.as_ref().is_some_and(|u| is_match_official(&u.role));
    let match_id = Uuid::parse_str(&id).ok();

    let mut version = use_signal(|| 0u32);
    let mut editing = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<(bool, String)>::None);

    // ---- Ressources ----
    let match_res = use_resource({
        let api = api.clone();
        let id = id.clone();
        move || {
            let api = api.clone();
            let id = id.clone();
            let _v = version();
            async move {
                match Uuid::parse_str(&id) {
                    Ok(u) => api.get_match(u).await,
                    Err(_) => Err("Identifiant de match invalide".to_string()),
                }
            }
        }
    });

    let sheet_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            let _v = version();
            async move {
                match match_id {
                    Some(u) => api.get_match_sheet(u).await.ok(),
                    None => None,
                }
            }
        }
    });

    let teams_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_equipes(None, None).await }
        }
    });
    let clubs_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_clubs().await }
        }
    });
    let players_res = use_resource({
        let api = api.clone();
        move || {
            let api = api.clone();
            async move { api.get_joueurs(None, None, None).await }
        }
    });

    let teams_list: Vec<Team> = match &*teams_res.read() {
        Some(Ok(t)) => t.clone(),
        _ => Vec::new(),
    };
    let clubs_list = match &*clubs_res.read() {
        Some(Ok(c)) => c.clone(),
        _ => Vec::new(),
    };
    let players_list: Vec<Player> = match &*players_res.read() {
        Some(Ok(p)) => p.clone(),
        _ => Vec::new(),
    };

    // ---- État du formulaire (initialisé une fois le match chargé) ----
    // On utilise des signaux optionnels initialisés au premier rendu du match.
    let m: Option<Match> = match &*match_res.read() {
        Some(Ok(m)) => Some(m.clone()),
        _ => None,
    };
    let sheet: Option<MatchSheet> = match &*sheet_res.read() {
        Some(s) => s.clone(),
        None => None,
    };

    // Signaux du formulaire — initialisés depuis la feuille existante ou le match
    let mut f_championnat = use_signal(String::new);
    let mut f_division = use_signal(String::new);
    let mut f_journee = use_signal(String::new);
    let mut f_heure_debut = use_signal(String::new);
    let mut f_heure_fin = use_signal(String::new);
    let mut f_temps_match = use_signal(String::new);
    let mut f_lieu = use_signal(String::new);
    let mut f_nom_resp_a = use_signal(String::new);
    let mut f_nom_resp_b = use_signal(String::new);
    let mut f_score_a = use_signal(String::new);
    let mut f_score_b = use_signal(String::new);
    let mut f_plaque = use_signal(String::new);
    let mut f_exempts_a = use_signal(String::new);
    let mut f_exempts_b = use_signal(String::new);
    let mut f_remarques = use_signal(String::new);
    let mut f_joueurs_a = use_signal(|| normalize_players(&[]));
    let mut f_joueurs_b = use_signal(|| normalize_players(&[]));

    // Initialise le formulaire quand on passe en mode édition
    let mut init_form = {
        let m = m.clone();
        let sheet = sheet.clone();
        move || {
            if let Some(ref match_data) = m {
                let s = sheet.clone();
                f_championnat.set(
                    s.as_ref()
                        .and_then(|x| x.championnat.clone())
                        .unwrap_or_default(),
                );
                f_division.set(
                    s.as_ref()
                        .and_then(|x| x.division.clone())
                        .unwrap_or_default(),
                );
                f_journee.set(
                    s.as_ref()
                        .and_then(|x| x.journee)
                        .or(match_data.journee)
                        .map(|j| j.to_string())
                        .unwrap_or_default(),
                );
                f_heure_debut.set(
                    s.as_ref()
                        .and_then(|x| x.heure_debut.clone())
                        .or(match_data.time.clone())
                        .unwrap_or_default(),
                );
                f_heure_fin.set(
                    s.as_ref()
                        .and_then(|x| x.heure_fin.clone())
                        .unwrap_or_default(),
                );
                f_temps_match.set(
                    s.as_ref()
                        .and_then(|x| x.temps_match.clone())
                        .or(match_data.duration.clone())
                        .unwrap_or_default(),
                );
                f_lieu.set(
                    s.as_ref()
                        .and_then(|x| x.lieu.clone())
                        .or(match_data.location.clone())
                        .unwrap_or_default(),
                );
                f_nom_resp_a.set(
                    s.as_ref()
                        .and_then(|x| x.nom_responsable_a.clone())
                        .unwrap_or_default(),
                );
                f_nom_resp_b.set(
                    s.as_ref()
                        .and_then(|x| x.nom_responsable_b.clone())
                        .unwrap_or_default(),
                );
                f_score_a.set(
                    s.as_ref()
                        .and_then(|x| x.score_a)
                        .or(match_data.team1_score)
                        .map(|v| v.to_string())
                        .unwrap_or_default(),
                );
                f_score_b.set(
                    s.as_ref()
                        .and_then(|x| x.score_b)
                        .or(match_data.team2_score)
                        .map(|v| v.to_string())
                        .unwrap_or_default(),
                );
                f_plaque.set(
                    s.as_ref()
                        .and_then(|x| x.plaque.clone())
                        .unwrap_or_default(),
                );
                f_exempts_a.set(
                    s.as_ref()
                        .and_then(|x| x.exempts_a)
                        .map(|v| v.to_string())
                        .unwrap_or_default(),
                );
                f_exempts_b.set(
                    s.as_ref()
                        .and_then(|x| x.exempts_b)
                        .map(|v| v.to_string())
                        .unwrap_or_default(),
                );
                f_remarques.set(
                    s.as_ref()
                        .and_then(|x| x.remarques.clone())
                        .unwrap_or_default(),
                );
                f_joueurs_a.set(normalize_players(
                    &s.as_ref().map(|x| x.joueurs_a.clone()).unwrap_or_default(),
                ));
                f_joueurs_b.set(normalize_players(
                    &s.as_ref().map(|x| x.joueurs_b.clone()).unwrap_or_default(),
                ));
            }
        }
    };

    // ---- Rendu ----
    let Some(match_data) = m else {
        return rsx! {
            Layout {
                main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                    div { class: "max-w-5xl mx-auto",
                        match &*match_res.read() {
                            Some(Err(e)) => rsx! { p { class: "page-error", "Match introuvable : {e}" } },
                            _ => rsx! { p { class: "page-empty", "Chargement…" } },
                        }
                    }
                }
            }
        };
    };

    let name1 = team_name(&teams_list, &clubs_list, &match_data.team1_id);
    let name2 = team_name(&teams_list, &clubs_list, &match_data.team2_id);
    let date_str = format_date_fr(&match_data.date);
    let club_a_id = sheet
        .as_ref()
        .map(|s| s.club_a_id)
        .unwrap_or(match_data.team1_id);
    let club_b_id = sheet
        .as_ref()
        .map(|s| s.club_b_id)
        .unwrap_or(match_data.team2_id);

    let players_a: Vec<Player> = players_list
        .iter()
        .filter(|p| p.club_id == club_a_id)
        .cloned()
        .collect();
    let players_b: Vec<Player> = players_list
        .iter()
        .filter(|p| p.club_id == club_b_id)
        .cloned()
        .collect();

    let is_editing = editing();

    // Action de sauvegarde
    let handle_save = {
        let api = api.clone();
        let match_id = match_data.id;
        move |_| {
            let api = api.clone();
            busy.set(true);
            feedback.set(None);

            let req = UpsertMatchSheetRequest {
                championnat: non_empty(&f_championnat.read()),
                division: non_empty(&f_division.read()),
                date: match_data.date,
                journee: f_journee.read().parse::<i32>().ok(),
                heure_debut: non_empty(&f_heure_debut.read()),
                heure_fin: non_empty(&f_heure_fin.read()),
                temps_match: non_empty(&f_temps_match.read()),
                lieu: non_empty(&f_lieu.read()),
                club_a_id,
                club_b_id,
                nom_responsable_a: non_empty(&f_nom_resp_a.read()),
                nom_responsable_b: non_empty(&f_nom_resp_b.read()),
                joueurs_a: f_joueurs_a.read().clone(),
                joueurs_b: f_joueurs_b.read().clone(),
                score_a: f_score_a.read().parse::<i32>().ok(),
                score_b: f_score_b.read().parse::<i32>().ok(),
                plaque: non_empty(&f_plaque.read()),
                exempts_a: f_exempts_a.read().parse::<i32>().ok(),
                exempts_b: f_exempts_b.read().parse::<i32>().ok(),
                remarques: non_empty(&f_remarques.read()),
                signature_a: None,
                signature_b: None,
            };

            spawn(async move {
                match api.upsert_match_sheet(match_id, &req).await {
                    Ok(_) => {
                        feedback.set(Some((true, "Feuille de match enregistrée".to_string())));
                        editing.set(false);
                        version.set(version() + 1);
                    }
                    Err(e) => feedback.set(Some((false, e))),
                }
                busy.set(false);
            });
        }
    };

    rsx! {
        Layout {
            main { class: "flex-1 px-4 py-6 lg:px-8 lg:py-8",
                div { class: "max-w-5xl mx-auto",
                    // ---- Titre ----
                    div { class: "flex items-center justify-between flex-wrap gap-2 mb-4",
                        div {
                            h1 { class: "page-title", "Feuille de Match" }
                            p { class: "page-sub",
                                "{name1} — {name2}"
                                span { class: "badge", "  {match_status_label(&match_data.status)}" }
                            }
                        }
                        Link { to: "/arbitrage/{match_data.id}", class: "badge", "← Retour au match" }
                    }

                    // ---- En-tête officiel ----
                    div { class: "page-card mb-4 text-center",
                        p { class: "text-sm font-bold uppercase tracking-wide", "Commission Deux-Sévrienne du Palet" }
                        h2 { class: "text-xl font-bold", "Feuille de Match 2026-2027" }
                    }

                    // ---- Feedback ----
                    if let Some((ok, msg)) = &*feedback.read() {
                        if *ok {
                            p { class: "page-sub text-green-500 mb-4", "{msg}" }
                        } else {
                            p { class: "page-error mb-4", "{msg}" }
                        }
                    }

                    if is_editing && can_edit {
                        // ============ MODE ÉDITION ============
                        div { class: "page-detail",
                            // Informations du match
                            section { class: "page-card",
                                h3 { class: "page-title", "Informations du match" }
                                div { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                                    label { class: "page-form",
                                        "Championnat"
                                        input {
                                            class: "page-input",
                                            r#type: "text",
                                            placeholder: "Ex. Championnat Départemental 79",
                                            value: "{f_championnat}",
                                            oninput: move |e| f_championnat.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Division"
                                        input {
                                            class: "page-input",
                                            r#type: "text",
                                            placeholder: "Ex. D1, D2…",
                                            value: "{f_division}",
                                            oninput: move |e| f_division.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Date"
                                        input { class: "page-input", r#type: "text", value: "{date_str}", disabled: true }
                                    }
                                    label { class: "page-form",
                                        "Journée N°"
                                        input {
                                            class: "page-input",
                                            r#type: "number",
                                            min: "1",
                                            value: "{f_journee}",
                                            oninput: move |e| f_journee.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Heure début"
                                        input {
                                            class: "page-input",
                                            r#type: "time",
                                            value: "{f_heure_debut}",
                                            oninput: move |e| f_heure_debut.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Heure fin"
                                        input {
                                            class: "page-input",
                                            r#type: "time",
                                            value: "{f_heure_fin}",
                                            oninput: move |e| f_heure_fin.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Temps de match"
                                        input {
                                            class: "page-input",
                                            r#type: "text",
                                            placeholder: "Ex. 2h00",
                                            value: "{f_temps_match}",
                                            oninput: move |e| f_temps_match.set(e.value()),
                                        }
                                    }
                                    label { class: "page-form",
                                        "Lieu"
                                        input {
                                            class: "page-input",
                                            r#type: "text",
                                            value: "{f_lieu}",
                                            oninput: move |e| f_lieu.set(e.value()),
                                        }
                                    }
                                }
                            }

                            // Composition des équipes
                            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
                                // Club A
                                section { class: "page-card",
                                    h3 { class: "page-title", "CLUB — A : {name1}" }
                                    PlayersEditTable {
                                        players_signal: f_joueurs_a,
                                        available_players: players_a.clone(),
                                    }
                                    div { class: "page-form mt-4",
                                        label {
                                            "Nom du Responsable CLUB A"
                                            input {
                                                class: "page-input",
                                                r#type: "text",
                                                value: "{f_nom_resp_a}",
                                                oninput: move |e| f_nom_resp_a.set(e.value()),
                                            }
                                        }
                                        div { class: "grid grid-cols-2 gap-4",
                                            label {
                                                "Score A"
                                                input {
                                                    class: "page-input",
                                                    r#type: "number",
                                                    min: "0",
                                                    value: "{f_score_a}",
                                                    oninput: move |e| f_score_a.set(e.value()),
                                                }
                                            }
                                            label {
                                                "Exempts A"
                                                input {
                                                    class: "page-input",
                                                    r#type: "number",
                                                    min: "0",
                                                    value: "{f_exempts_a}",
                                                    oninput: move |e| f_exempts_a.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                }

                                // Club B
                                section { class: "page-card",
                                    h3 { class: "page-title", "CLUB — B : {name2}" }
                                    PlayersEditTable {
                                        players_signal: f_joueurs_b,
                                        available_players: players_b.clone(),
                                    }
                                    div { class: "page-form mt-4",
                                        label {
                                            "Nom du Responsable CLUB B"
                                            input {
                                                class: "page-input",
                                                r#type: "text",
                                                value: "{f_nom_resp_b}",
                                                oninput: move |e| f_nom_resp_b.set(e.value()),
                                            }
                                        }
                                        div { class: "grid grid-cols-2 gap-4",
                                            label {
                                                "Score B"
                                                input {
                                                    class: "page-input",
                                                    r#type: "number",
                                                    min: "0",
                                                    value: "{f_score_b}",
                                                    oninput: move |e| f_score_b.set(e.value()),
                                                }
                                            }
                                            label {
                                                "Exempts B"
                                                input {
                                                    class: "page-input",
                                                    r#type: "number",
                                                    min: "0",
                                                    value: "{f_exempts_b}",
                                                    oninput: move |e| f_exempts_b.set(e.value()),
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Plaque et remarques
                            section { class: "page-card",
                                h3 { class: "page-title", "Plaque et remarques" }
                                div { class: "page-form",
                                    label {
                                        "Plaque"
                                        input {
                                            class: "page-input",
                                            r#type: "text",
                                            placeholder: "Référence de la plaque utilisée",
                                            value: "{f_plaque}",
                                            oninput: move |e| f_plaque.set(e.value()),
                                        }
                                    }
                                    label {
                                        "Remarques, réserves, réclamations, divers"
                                        textarea {
                                            class: "page-input min-h-24",
                                            placeholder: "Observations, réclamations, signatures…",
                                            value: "{f_remarques}",
                                            oninput: move |e| f_remarques.set(e.value()),
                                        }
                                    }
                                }
                            }

                            // Actions
                            section { class: "page-card flex gap-4",
                                Button {
                                    variant: ButtonVariant::Primary,
                                    size: ButtonSize::M,
                                    disabled: busy(),
                                    onclick: handle_save,
                                    "Enregistrer la feuille de match"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::M,
                                    disabled: busy(),
                                    onclick: move |_| editing.set(false),
                                    "Annuler"
                                }
                            }
                        }
                    } else {
                        // ============ MODE LECTURE ============
                        div { class: "page-detail",
                            // Informations du match
                            section { class: "page-card",
                                h3 { class: "page-title", "Informations du match" }
                                div { class: "grid grid-cols-2 md:grid-cols-4 gap-4 text-sm",
                                    InfoItem { label: "Championnat", value: sheet.as_ref().and_then(|s| s.championnat.clone()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Division", value: sheet.as_ref().and_then(|s| s.division.clone()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Date", value: date_str.clone() }
                                    InfoItem { label: "Journée", value: sheet.as_ref().and_then(|s| s.journee).or(match_data.journee).map(|j| j.to_string()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Heure début", value: sheet.as_ref().and_then(|s| s.heure_debut.clone()).or(match_data.time.clone()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Heure fin", value: sheet.as_ref().and_then(|s| s.heure_fin.clone()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Temps match", value: sheet.as_ref().and_then(|s| s.temps_match.clone()).or(match_data.duration.clone()).unwrap_or_else(|| DASH.to_string()) }
                                    InfoItem { label: "Lieu", value: sheet.as_ref().and_then(|s| s.lieu.clone()).or(match_data.location.clone()).unwrap_or_else(|| DASH.to_string()) }
                                }
                            }

                            // Score final
                            section { class: "page-card text-center",
                                h3 { class: "page-title", "Score final" }
                                div { class: "flex items-center justify-center gap-8 text-3xl font-bold py-4",
                                    div {
                                        p { class: "text-lg", "{name1}" }
                                        p { class: "text-4xl text-brand-green-500",
                                            "{sheet.as_ref().and_then(|s| s.score_a).or(match_data.team1_score).map(|s| s.to_string()).unwrap_or_else(|| DASH.to_string())}"
                                        }
                                    }
                                    span { class: "text-2xl muted", "{DASH}" }
                                    div {
                                        p { class: "text-lg", "{name2}" }
                                        p { class: "text-4xl text-brand-orange-500",
                                            "{sheet.as_ref().and_then(|s| s.score_b).or(match_data.team2_score).map(|s| s.to_string()).unwrap_or_else(|| DASH.to_string())}"
                                        }
                                    }
                                }
                                if let Some(s) = &sheet {
                                    if s.plaque.is_some() || s.exempts_a.is_some() || s.exempts_b.is_some() {
                                        p { class: "page-sub",
                                            if let Some(p) = &s.plaque { span { "Plaque : {p}  " } }
                                            if let Some(e) = s.exempts_a { span { "Exempts A : {e}  " } }
                                            if let Some(e) = s.exempts_b { span { "Exempts B : {e}" } }
                                        }
                                    }
                                }
                            }

                            // Composition des équipes
                            if let Some(s) = &sheet {
                                if !s.joueurs_a.is_empty() || !s.joueurs_b.is_empty() {
                                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
                                        section { class: "page-card",
                                            h3 { class: "page-title", "CLUB — A : {name1}" }
                                            PlayersReadOnlyTable { players: s.joueurs_a.clone() }
                                            if let Some(resp) = &s.nom_responsable_a {
                                                p { class: "page-sub mt-2", "Responsable : {resp}" }
                                            }
                                        }
                                        section { class: "page-card",
                                            h3 { class: "page-title", "CLUB — B : {name2}" }
                                            PlayersReadOnlyTable { players: s.joueurs_b.clone() }
                                            if let Some(resp) = &s.nom_responsable_b {
                                                p { class: "page-sub mt-2", "Responsable : {resp}" }
                                            }
                                        }
                                    }
                                }

                                // Remarques
                                if let Some(rem) = &s.remarques {
                                    section { class: "page-card",
                                        h3 { class: "page-title", "Remarques, réserves, réclamations" }
                                        p { class: "whitespace-pre-wrap", "{rem}" }
                                    }
                                }
                            } else {
                                section { class: "page-card",
                                    p { class: "page-empty",
                                        "Aucune feuille de match n'a encore été remplie pour cette rencontre."
                                    }
                                }
                            }

                            // Bouton d'édition
                            if can_edit {
                                section { class: "page-card",
                                    Button {
                                        variant: ButtonVariant::Primary,
                                        size: ButtonSize::M,
                                        onclick: move |_| {
                                            init_form();
                                            editing.set(true);
                                        },
                                        if sheet.is_some() {
                                            "Modifier la feuille de match"
                                        } else {
                                            "Remplir la feuille de match"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // ---- Pied de page officiel ----
                    footer { class: "page-card text-center text-xs muted mt-4",
                        p { "Saisir les scores sur le-palet.com avant 10h00 le samedi matin." }
                        p { "Envoyer cette feuille avant le mardi minuit suivant la rencontre." }
                        p { "Contact : Mr Landrit André — 34 Rue des Joncs — 79380 SAINT ANDRE SUR SEVRE" }
                        p { "E-mail : cdsp79@sportrural.fr (préciser l'objet et le nom de votre club)" }
                    }
                }
            }
        }
    }
}

/// Petit composant pour afficher une paire label/valeur.
#[component]
fn InfoItem(label: String, value: String) -> Element {
    rsx! {
        div {
            dt { class: "font-bold muted", "{label}" }
            dd { "{value}" }
        }
    }
}

/// Props de la table d'édition des joueurs.
#[derive(Props, Clone, PartialEq)]
pub struct PlayersEditTableProps {
    pub players_signal: Signal<Vec<MatchSheetPlayer>>,
    pub available_players: Vec<Player>,
}

/// Table d'édition des 6 postes joueur (P-1 à P-6).
#[component]
pub fn PlayersEditTable(props: PlayersEditTableProps) -> Element {
    let players = props.players_signal.read().clone();

    rsx! {
        div { class: "table-wrap",
            table { class: "table",
                thead {
                    tr {
                        th { "Poste" }
                        th { "Joueur" }
                        th { "N° Licence" }
                        th { "Jeune" }
                        th { "Pts +" }
                        th { "Pts −" }
                    }
                }
                tbody {
                    for (idx, player) in players.iter().enumerate() {
                        PlayerEditRow {
                            key: "{player.position}",
                            index: idx,
                            player: player.clone(),
                            players_signal: props.players_signal,
                            available_players: props.available_players.clone(),
                        }
                    }
                }
            }
        }
    }
}

/// Props d'une ligne d'édition joueur.
#[derive(Props, Clone, PartialEq)]
pub struct PlayerEditRowProps {
    pub index: usize,
    pub player: MatchSheetPlayer,
    pub players_signal: Signal<Vec<MatchSheetPlayer>>,
    pub available_players: Vec<Player>,
}

/// Ligne d'édition d'un poste joueur.
#[component]
pub fn PlayerEditRow(props: PlayerEditRowProps) -> Element {
    let idx = props.index;
    let player = props.player.clone();
    let players_signal = props.players_signal;
    let available = props.available_players.clone();

    rsx! {
        tr {
            td { class: "font-bold", "P-{player.position}" }
            td {
                select {
                    class: "page-input",
                    value: "{player.player_id.map(|id| id.to_string()).unwrap_or_default()}",
                    onchange: move |e: FormEvent| {
                        let val = e.value();
                        let mut sig = players_signal;
                        let available = available.clone();
                        let mut list = sig.read().clone();
                        if let Some(p) = list.get_mut(idx) {
                            if val.is_empty() {
                                p.player_id = None;
                                p.nom_prenom = String::new();
                                p.licence = None;
                            } else if let Ok(pid) = Uuid::parse_str(&val) {
                                p.player_id = Some(pid);
                                if let Some(pl) = available.iter().find(|x| x.id == pid) {
                                    p.nom_prenom = pl.full_name.clone();
                                    p.licence = Some(pl.license_number.clone());
                                }
                            }
                        }
                        sig.set(list);
                    },
                    option { value: "", "{DASH} Sélectionner {DASH}" }
                    for p in &props.available_players {
                        option { value: "{p.id}", "{p.full_name}" }
                    }
                }
                if player.player_id.is_none() {
                    input {
                        class: "page-input mt-1",
                        r#type: "text",
                        placeholder: "Nom / Prénom (saisie libre)",
                        value: "{player.nom_prenom}",
                        oninput: move |e| {
                            let mut sig = players_signal;
                            let mut list = sig.read().clone();
                            if let Some(p) = list.get_mut(idx) {
                                p.nom_prenom = e.value();
                            }
                            sig.set(list);
                        },
                    }
                }
            }
            td {
                input {
                    class: "page-input",
                    r#type: "text",
                    placeholder: "N° licence",
                    value: "{player.licence.clone().unwrap_or_default()}",
                    oninput: move |e| {
                        let mut sig = players_signal;
                        let mut list = sig.read().clone();
                        if let Some(p) = list.get_mut(idx) {
                            p.licence = non_empty(&e.value());
                        }
                        sig.set(list);
                    },
                }
            }
            td { class: "text-center",
                input {
                    r#type: "checkbox",
                    checked: player.jeune,
                    onchange: move |e| {
                        let mut sig = players_signal;
                        let mut list = sig.read().clone();
                        if let Some(p) = list.get_mut(idx) {
                            p.jeune = e.checked();
                        }
                        sig.set(list);
                    },
                }
            }
            td {
                input {
                    class: "page-input w-16",
                    r#type: "number",
                    min: "0",
                    value: "{player.points_marques.map(|p| p.to_string()).unwrap_or_default()}",
                    oninput: move |e| {
                        let mut sig = players_signal;
                        let mut list = sig.read().clone();
                        if let Some(p) = list.get_mut(idx) {
                            p.points_marques = e.value().parse::<i32>().ok();
                        }
                        sig.set(list);
                    },
                }
            }
            td {
                input {
                    class: "page-input w-16",
                    r#type: "number",
                    min: "0",
                    value: "{player.points_encaisses.map(|p| p.to_string()).unwrap_or_default()}",
                    oninput: move |e| {
                        let mut sig = players_signal;
                        let mut list = sig.read().clone();
                        if let Some(p) = list.get_mut(idx) {
                            p.points_encaisses = e.value().parse::<i32>().ok();
                        }
                        sig.set(list);
                    },
                }
            }
        }
    }
}

/// Props de la table lecture seule des joueurs.
#[derive(Props, Clone, PartialEq)]
pub struct PlayersReadOnlyTableProps {
    pub players: Vec<MatchSheetPlayer>,
}

/// Table des joueurs en lecture seule.
#[component]
pub fn PlayersReadOnlyTable(props: PlayersReadOnlyTableProps) -> Element {
    let players = normalize_players(&props.players);
    let has_data = players
        .iter()
        .any(|p| !p.nom_prenom.is_empty() || p.player_id.is_some());

    if !has_data {
        return rsx! { p { class: "page-empty", "Aucun joueur renseigné." } };
    }

    rsx! {
        div { class: "table-wrap",
            table { class: "table",
                thead {
                    tr {
                        th { "Poste" }
                        th { "Nom / Prénom" }
                        th { "N°" }
                        th { "Jeune" }
                        th { "Pts +" }
                        th { "Pts −" }
                    }
                }
                tbody {
                    for player in players.iter().filter(|p| !p.nom_prenom.is_empty() || p.player_id.is_some()) {
                        tr { key: "{player.position}",
                            td { class: "font-bold", "P-{player.position}" }
                            td { "{player.nom_prenom}" }
                            td { "{player.licence.clone().unwrap_or_else(|| DASH.to_string())}" }
                            td { class: "text-center", if player.jeune { "✓" } else { "" } }
                            td { "{player.points_marques.map(|p| p.to_string()).unwrap_or_else(|| DASH.to_string())}" }
                            td { "{player.points_encaisses.map(|p| p.to_string()).unwrap_or_else(|| DASH.to_string())}" }
                        }
                    }
                }
            }
        }
    }
}
