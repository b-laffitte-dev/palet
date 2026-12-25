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
            guard_action(&route, None, None),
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
            guard_action(&route, None, None),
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
            guard_action(&route, Some(UserRole::Fan), None),
            GuardAction::Allow,
            "{route:?} devrait être accessible à un fan"
        );
    }
    let trop_haut = [Route::MonClub, Route::Arbitrage, Route::Admin];
    for route in trop_haut {
        assert_eq!(
            guard_action(&route, Some(UserRole::Fan), None),
            GuardAction::Redirect(Route::Home),
            "{route:?} devrait rediriger un fan vers /"
        );
    }
}

#[test]
fn chaque_role_accede_a_son_perimetre_et_pas_au_dessus() {
    // Club : mon-club OK, arbitrage et admin non.
    assert_eq!(
        guard_action(&Route::MonClub, Some(UserRole::Club), None),
        GuardAction::Allow
    );
    assert_eq!(
        guard_action(&Route::Arbitrage, Some(UserRole::Club), None),
        GuardAction::Redirect(Route::Home)
    );
    assert_eq!(
        guard_action(&Route::Admin, Some(UserRole::Club), None),
        GuardAction::Redirect(Route::Home)
    );
    // Federation : arbitrage OK, admin non.
    assert_eq!(
        guard_action(
            &Route::ArbitrageMatch { id: "1".into() },
            Some(UserRole::Federation),
            None
        ),
        GuardAction::Allow
    );
    assert_eq!(
        guard_action(&Route::Admin, Some(UserRole::Federation), None),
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
            guard_action(&route, Some(UserRole::SuperAdmin), None),
            GuardAction::Allow,
            "{route:?} devrait être accessible au super admin"
        );
    }
}

#[test]
fn connecte_sur_connexion_ou_inscription_est_redirige_vers_home() {
    for role in [UserRole::Fan, UserRole::SuperAdmin] {
        assert_eq!(
            guard_action(&Route::Connexion, Some(role), None),
            GuardAction::Redirect(Route::Home)
        );
        assert_eq!(
            guard_action(&Route::Inscription, Some(role), None),
            GuardAction::Redirect(Route::Home)
        );
    }
}

#[test]
fn menu_anonyme_ne_contient_que_federation_et_blog() {
    let liens = nav_links(false);
    assert_eq!(
        liens,
        &[("Fédération", "/federation"), ("Blog", "/actualites")]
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
    assert!(liens.contains(&("Blog", "/actualites")));
}

#[test]
fn detail_club_anonyme_redirige_vers_federation() {
    let route = Route::ClubDetail { id: "x".into() };
    assert_eq!(
        guard_action(&route, None, None),
        GuardAction::Redirect(Route::Federation)
    );
}

#[test]
fn detail_club_sans_club_rattache_redirige_vers_la_liste() {
    let mon_club = Uuid::new_v4();
    let autre = Uuid::new_v4();
    for role in [UserRole::Fan, UserRole::Joueur, UserRole::Club] {
        // aucun club rattaché -> aucun détail accessible
        assert_eq!(
            guard_action(
                &Route::ClubDetail {
                    id: autre.to_string()
                },
                Some(role),
                None
            ),
            GuardAction::Redirect(Route::Clubs),
            "{role:?} sans club"
        );
        // id illisible -> liste aussi
        assert_eq!(
            guard_action(
                &Route::ClubDetail {
                    id: "pas-un-uuid".into()
                },
                Some(role),
                Some(mon_club)
            ),
            GuardAction::Redirect(Route::Clubs)
        );
    }
}

#[test]
fn detail_club_hors_federation_seul_son_propre_club_est_autorise() {
    let mon_club = Uuid::new_v4();
    let autre = Uuid::new_v4();
    // Seul un responsable de club (rôle Club) voit le détail d'un club :
    // son propre club est autorisé, tout autre redirige vers la liste.
    assert_eq!(
        guard_action(
            &Route::ClubDetail {
                id: mon_club.to_string()
            },
            Some(UserRole::Club),
            Some(mon_club)
        ),
        GuardAction::Allow,
        "club sur son club"
    );
    assert_eq!(
        guard_action(
            &Route::ClubDetail {
                id: autre.to_string()
            },
            Some(UserRole::Club),
            Some(mon_club)
        ),
        GuardAction::Redirect(Route::Clubs),
        "club sur un autre club"
    );
}

#[test]
fn detail_club_fan_ou_joueur_jamais_autorise_meme_avec_club_id() {
    // Régression issue #33 : un club_id forgé (ex. à l'inscription) ne
    // doit plus donner accès au détail club à un fan/joueur.
    let mon_club = Uuid::new_v4();
    for role in [UserRole::Fan, UserRole::Joueur] {
        assert_eq!(
            guard_action(
                &Route::ClubDetail {
                    id: mon_club.to_string()
                },
                Some(role),
                Some(mon_club)
            ),
            GuardAction::Redirect(Route::Clubs),
            "{role:?} avec club_id forgé ne doit pas voir le détail club"
        );
    }
}

#[test]
fn detail_club_federation_et_super_admin_voient_tous_les_clubs() {
    let club = Uuid::new_v4();
    let route = Route::ClubDetail {
        id: club.to_string(),
    };
    for role in [UserRole::Federation, UserRole::SuperAdmin] {
        assert_eq!(
            guard_action(&route, Some(role), None),
            GuardAction::Allow,
            "{role:?}"
        );
    }
}

#[test]
fn liste_clubs_reste_accessible_a_tout_compte_connecte() {
    for role in [
        UserRole::Fan,
        UserRole::Joueur,
        UserRole::Club,
        UserRole::Federation,
        UserRole::SuperAdmin,
    ] {
        assert_eq!(
            guard_action(&Route::Clubs, Some(role), None),
            GuardAction::Allow,
            "{role:?}"
        );
    }
    assert_eq!(
        guard_action(&Route::Clubs, None, None),
        GuardAction::Redirect(Route::Federation)
    );
}
