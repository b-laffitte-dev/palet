//! Helpers de navigation : section du menu active selon la route courante,
//! et matrice d'accès RBAC des routes selon le rôle de l'utilisateur.

use crate::Route;
use palet_shared::UserRole;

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
/// (`None` = visiteur anonyme).
///
/// - Pages publiques : accessibles sans être connecté ; `connexion`/
///   `inscription` redirigent vers la home quand on est déjà connecté.
/// - Route protégée : il faut un rôle suffisant (`role.at_least(required)`) ;
///   un anonyme est redirigé vers la page fédération (accueil public), un
///   connecté sans le rôle suffisant vers la home.
pub(crate) fn guard_action(route: &Route, role: Option<UserRole>) -> GuardAction {
    if matches!(route, Route::Connexion | Route::Inscription) && role.is_some() {
        return GuardAction::Redirect(Route::Home);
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
    ("Actualités", "/actualites"),
];

const NAV_LINKS_PUBLIC: &[(&str, &str)] =
    &[("Fédération", "/federation"), ("Actualités", "/actualites")];

pub(crate) fn nav_links(connected: bool) -> &'static [(&'static str, &'static str)] {
    if connected {
        NAV_LINKS_ALL
    } else {
        NAV_LINKS_PUBLIC
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_section_active_sa_route() {
        let cases: Vec<(Route, &str)> = vec![
            (Route::Championnats, "/championnats"),
            (Route::Tournois, "/tournois"),
            (Route::Clubs, "/clubs"),
            (Route::Joueurs, "/joueurs"),
            (Route::Actualites, "/actualites"),
            (Route::Federation, "/federation"),
        ];
        for (route, expected) in cases {
            assert_eq!(active_section(&route), expected);
        }
    }

    #[test]
    fn les_pages_detail_activent_la_section_parente() {
        assert_eq!(
            active_section(&Route::ChampionnatDetail { id: "x".into() }),
            "/championnats"
        );
        assert_eq!(
            active_section(&Route::TournamentDetail { id: "x".into() }),
            "/tournois"
        );
        assert_eq!(
            active_section(&Route::ClubDetail { id: "x".into() }),
            "/clubs"
        );
        assert_eq!(
            active_section(&Route::PlayerDetail { id: "x".into() }),
            "/joueurs"
        );
        assert_eq!(
            active_section(&Route::ActualiteDetail { id: "x".into() }),
            "/actualites"
        );
    }

    #[test]
    fn home_et_pages_sans_section_n_activent_rien() {
        assert_eq!(active_section(&Route::Home), "");
        assert_eq!(active_section(&Route::Connexion), "");
        assert_eq!(active_section(&Route::NotFound), "");
        assert_eq!(
            active_section(&Route::CatchAll {
                rest: vec!["x".into()]
            }),
            ""
        );
    }

    #[test]
    fn anonyme_accede_aux_pages_publiques() {
        let publiques = [
            Route::Federation,
            Route::Actualites,
            Route::ActualiteDetail { id: "1".into() },
            Route::Connexion,
            Route::Inscription,
            Route::NotFound,
            Route::CatchAll {
                rest: vec!["x".into()],
            },
        ];
        for route in publiques {
            assert_eq!(
                guard_action(&route, None),
                GuardAction::Allow,
                "{route:?} devrait être publique"
            );
        }
    }

    #[test]
    fn anonyme_est_redirige_vers_federation_sur_les_routes_protegees() {
        let protegees = [
            Route::Home,
            Route::Championnats,
            Route::ChampionnatDetail { id: "1".into() },
            Route::Tournois,
            Route::TournamentDetail { id: "1".into() },
            Route::Clubs,
            Route::ClubDetail { id: "1".into() },
            Route::Joueurs,
            Route::PlayerDetail { id: "1".into() },
            Route::MonCompte,
            Route::MonClub,
            Route::Arbitrage,
            Route::ArbitrageMatch { id: "1".into() },
            Route::Admin,
            Route::Recherche { q: "x".into() },
            Route::Notifications,
        ];
        for route in protegees {
            assert_eq!(
                guard_action(&route, None),
                GuardAction::Redirect(Route::Federation),
                "{route:?} devrait rediriger vers /federation"
            );
        }
    }

    #[test]
    fn fan_accede_aux_pages_fan_mais_pas_au_dessus() {
        let fan_routes = [
            Route::Home,
            Route::Championnats,
            Route::Tournois,
            Route::Clubs,
            Route::Joueurs,
            Route::MonCompte,
            Route::Notifications,
            Route::Recherche { q: "x".into() },
        ];
        for route in fan_routes {
            assert_eq!(
                guard_action(&route, Some(UserRole::Fan)),
                GuardAction::Allow,
                "{route:?} devrait être accessible à un fan"
            );
        }
        let trop_haut = [Route::MonClub, Route::Arbitrage, Route::Admin];
        for route in trop_haut {
            assert_eq!(
                guard_action(&route, Some(UserRole::Fan)),
                GuardAction::Redirect(Route::Home),
                "{route:?} devrait rediriger un fan vers /"
            );
        }
    }

    #[test]
    fn chaque_role_accede_a_son_perimetre_et_pas_au_dessus() {
        // Club : mon-club OK, arbitrage et admin non.
        assert_eq!(
            guard_action(&Route::MonClub, Some(UserRole::Club)),
            GuardAction::Allow
        );
        assert_eq!(
            guard_action(&Route::Arbitrage, Some(UserRole::Club)),
            GuardAction::Redirect(Route::Home)
        );
        assert_eq!(
            guard_action(&Route::Admin, Some(UserRole::Club)),
            GuardAction::Redirect(Route::Home)
        );
        // Federation : arbitrage OK, admin non.
        assert_eq!(
            guard_action(
                &Route::ArbitrageMatch { id: "1".into() },
                Some(UserRole::Federation)
            ),
            GuardAction::Allow
        );
        assert_eq!(
            guard_action(&Route::Admin, Some(UserRole::Federation)),
            GuardAction::Redirect(Route::Home)
        );
    }

    #[test]
    fn super_admin_accede_a_toutes_les_routes() {
        let routes = [
            Route::Home,
            Route::Championnats,
            Route::Clubs,
            Route::Joueurs,
            Route::Tournois,
            Route::Actualites,
            Route::Federation,
            Route::MonCompte,
            Route::MonClub,
            Route::Arbitrage,
            Route::Admin,
            Route::Notifications,
            Route::Recherche { q: "x".into() },
        ];
        for route in routes {
            assert_eq!(
                guard_action(&route, Some(UserRole::SuperAdmin)),
                GuardAction::Allow,
                "{route:?} devrait être accessible au super admin"
            );
        }
    }

    #[test]
    fn connecte_sur_connexion_ou_inscription_est_redirige_vers_home() {
        for role in [UserRole::Fan, UserRole::SuperAdmin] {
            assert_eq!(
                guard_action(&Route::Connexion, Some(role)),
                GuardAction::Redirect(Route::Home)
            );
            assert_eq!(
                guard_action(&Route::Inscription, Some(role)),
                GuardAction::Redirect(Route::Home)
            );
        }
    }

    #[test]
    fn menu_anonyme_ne_contient_que_federation_et_actualites() {
        let liens = nav_links(false);
        assert_eq!(
            liens,
            &[("Fédération", "/federation"), ("Actualités", "/actualites")]
        );
    }

    #[test]
    fn menu_connecte_contient_toutes_les_sections() {
        let liens = nav_links(true);
        assert!(liens.contains(&("Championnat", "/championnats")));
        assert!(liens.contains(&("Tournois", "/tournois")));
        assert!(liens.contains(&("Clubs", "/clubs")));
        assert!(liens.contains(&("Joueurs", "/joueurs")));
        assert!(liens.contains(&("Fédération", "/federation")));
        assert!(liens.contains(&("Actualités", "/actualites")));
    }
}
