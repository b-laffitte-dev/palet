//! Helpers de navigation : section du menu active selon la route courante,
//! et matrice d'accès RBAC des routes selon le rôle de l'utilisateur.

use crate::Route;
use palet_shared::UserRole;
use uuid::Uuid;

/// Href de la section de menu active pour une route donnée.
///
/// Les pages détail activent la section parente (ex. `/clubs/{id}` →
/// `/clubs`). La home et les pages sans section (404, compte, connexion…)
/// renvoient `""` : aucun lien actif.
pub(crate) fn active_section(route: &Route) -> &'static str {
    match route {
        Route::Championnats | Route::ChampionnatDetail { .. } => "/championnats",
        Route::Tournois | Route::TournamentDetail { .. } => "/tournois",
        Route::Clubs | Route::ClubDetail { .. } => "/clubs",
        Route::Joueurs | Route::PlayerDetail { .. } => "/joueurs",
        Route::Actualites | Route::ActualiteDetail { .. } => "/actualites",
        Route::Federation => "/federation",
        Route::Admin => "/admin",
        _ => "",
    }
}

/// Action décidée par le garde de route pour la route courante.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GuardAction {
    /// La route est accessible telle quelle.
    Allow,
    /// Rediriger vers cette route.
    Redirect(Route),
}

/// Rôle minimal requis pour accéder à une route (`None` = page publique).
///
/// Matrice d'accès (hiérarchie Fan < Joueur < Club < Federation < SuperAdmin) :
/// - **Public** : fédération, actualités, connexion, inscription, 404.
/// - **Fan** (tout compte connecté) : home, compétitions, clubs, joueurs,
///   recherche, notifications, mon compte.
/// - **Club** : espace club (`/mon-club`).
/// - **Federation** : arbitrage (`/arbitrage`).
/// - **SuperAdmin** : administration RBAC (`/admin`).
/// - **Détail club** (`/clubs/{id}`) : tout compte connecté, mais hors rôle
///   fédération+ seul le détail de **son propre club** est accessible
///   (sinon redirection vers la liste `/clubs`) — règle appliquée dans
///   [`guard_action`], qui a besoin du `club_id` du compte.
pub(crate) fn required_role(route: &Route) -> Option<UserRole> {
    match route {
        Route::Federation
        | Route::Actualites
        | Route::ActualiteDetail { .. }
        | Route::Connexion
        | Route::Inscription
        | Route::NotFound
        | Route::CatchAll { .. } => None,
        Route::MonClub => Some(UserRole::Club),
        Route::Arbitrage | Route::ArbitrageMatch { .. } => Some(UserRole::Federation),
        Route::Admin => Some(UserRole::SuperAdmin),
        _ => Some(UserRole::Fan),
    }
}

/// Décide de l'accès à une route selon le rôle de l'utilisateur
/// (`None` = visiteur anonyme) et, pour le détail d'un club, le `club_id`
/// du compte (`None` = aucun club rattaché).
///
/// - Pages publiques : accessibles sans être connecté ; `connexion`/
///   `inscription` redirigent vers la home quand on est déjà connecté.
/// - Route protégée : il faut un rôle suffisant (`role.at_least(required)`) ;
///   un anonyme est redirigé vers la page fédération (accueil public), un
///   connecté sans le rôle suffisant vers la home.
/// - Détail club `/clubs/{id}` : hors rôle fédération+, seul un
///   **responsable de club** (`role >= Club`) dont le `club_id` correspond
///   est autorisé ; les autres (fan/joueur, ou club sans correspondance)
///   redirigent vers `/clubs` (la liste reste visible par tous les comptes
///   connectés). Issue #33 : un `club_id` forgé à l'inscription ne suffit plus.
pub(crate) fn guard_action(
    route: &Route,
    role: Option<UserRole>,
    club_id: Option<Uuid>,
) -> GuardAction {
    if matches!(route, Route::Connexion | Route::Inscription) && role.is_some() {
        return GuardAction::Redirect(Route::Home);
    }
    if let Route::ClubDetail { id } = route {
        return match role {
            None => GuardAction::Redirect(Route::Federation),
            Some(role) if role.at_least(UserRole::Federation) => GuardAction::Allow,
            // Hors fédération+, seul un responsable de club (rôle Club) voit
            // le détail de SON propre club. Un fan/joueur est toujours
            // redirigé vers la liste, même s'il porte un club_id (issue #33 :
            // un club_id forgé à l'inscription ne donnait auparavant accès
            // au détail de n'importe quel club).
            Some(role) if role.at_least(UserRole::Club) => match (Uuid::parse_str(id), club_id) {
                (Ok(wanted), Some(own)) if wanted == own => GuardAction::Allow,
                _ => GuardAction::Redirect(Route::Clubs),
            },
            Some(_) => GuardAction::Redirect(Route::Clubs),
        };
    }
    match required_role(route) {
        None => GuardAction::Allow,
        Some(required) => match role {
            Some(role) if role.at_least(required) => GuardAction::Allow,
            Some(_) => GuardAction::Redirect(Route::Home),
            None => GuardAction::Redirect(Route::Federation),
        },
    }
}

/// Liens du menu principal selon l'état de connexion : un visiteur anonyme
/// ne voit que la fédération et les actualités.
const NAV_LINKS_ALL: &[(&str, &str)] = &[
    ("Championnat", "/championnats"),
    ("Tournois", "/tournois"),
    ("Clubs", "/clubs"),
    ("Joueurs", "/joueurs"),
    ("Fédération", "/federation"),
    ("Blog", "/actualites"),
];

const NAV_LINKS_PUBLIC: &[(&str, &str)] = &[("Fédération", "/federation"), ("Blog", "/actualites")];

pub(crate) fn nav_links(connected: bool) -> &'static [(&'static str, &'static str)] {
    if connected {
        NAV_LINKS_ALL
    } else {
        NAV_LINKS_PUBLIC
    }
}

#[cfg(test)]
mod tests;
