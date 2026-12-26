//! Enregistrement des routes HTTP, source unique pour le serveur et les tests.

use crate::handlers::{
    auth_handler, availability_handler, championship_handler, club_handler, competition_handler,
    division_handler, health_handler, league_handler, match_handler, match_sheet_handler,
    news_handler, notification_handler, player_handler, search_handler, stats_handler,
    team_handler,
};
use actix_web::web;

mod admin;
pub use admin::admin_scope;

/// Enregistre toutes les routes métier hors Swagger et handler 404.
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    // Health check endpoint
    cfg.route("/health", web::get().to(health_handler::health_check))
        // Auth endpoints (register/login/refresh publics, me/logout avec JWT)
        .service(
            web::scope("/auth")
                .route("/register", web::post().to(auth_handler::register))
                .route("/login", web::post().to(auth_handler::login))
                .route("/refresh", web::post().to(auth_handler::refresh))
                .route("/me", web::get().to(auth_handler::me))
                .route("/logout", web::post().to(auth_handler::logout)),
        )
        // Espace super admin : RBAC et CRUD, source unique partagée avec les tests.
        .service(admin_scope())
        // Club endpoints
        .service(
            web::scope("/clubs")
                .route("", web::get().to(club_handler::get_clubs))
                .route("", web::post().to(club_handler::create_club))
                .route("/{id}", web::get().to(club_handler::get_club))
                .route(
                    "/{id}/divisions",
                    web::get().to(club_handler::get_club_divisions),
                )
                .route(
                    "/{id}/divisions",
                    web::post().to(club_handler::assign_division_to_club),
                )
                .route(
                    "/{id}/divisions/assignments",
                    web::get().to(club_handler::get_club_division_assignments),
                )
                .route(
                    "/{id}/divisions/{division_id}",
                    web::delete().to(club_handler::remove_division_from_club),
                ),
        )
        // Match endpoints
        .service(
            web::scope("/matchs")
                .route("", web::get().to(match_handler::get_matches))
                .route("", web::post().to(match_handler::create_match))
                .route("/{id}", web::get().to(match_handler::get_match))
                .route("/{id}", web::put().to(match_handler::update_match))
                .route("/{id}", web::delete().to(match_handler::delete_match))
                .route(
                    "/championship/{championship_id}",
                    web::get().to(match_handler::get_matches_by_championship),
                )
                .route(
                    "/tournament/{tournament_id}",
                    web::get().to(match_handler::get_matches_by_tournament),
                )
                .route(
                    "/status/{status}",
                    web::get().to(match_handler::get_matches_by_status),
                )
                .route("/{id}/start", web::post().to(match_handler::start_match))
                .route(
                    "/{id}/complete",
                    web::post().to(match_handler::complete_match),
                )
                .route("/{id}/manche", web::post().to(match_handler::add_manche))
                .route(
                    "/{id}/dispos",
                    web::get().to(availability_handler::get_dispos),
                )
                .route(
                    "/{id}/dispo",
                    web::post().to(availability_handler::set_dispo),
                )
                .route("/{id}/verify", web::post().to(match_handler::verify_match))
                .route(
                    "/{id}/unverify",
                    web::post().to(match_handler::unverify_match),
                )
                .route(
                    "/{id}/feuille",
                    web::get().to(match_sheet_handler::get_match_sheet),
                )
                .route(
                    "/{id}/feuille",
                    web::put().to(match_sheet_handler::upsert_match_sheet),
                )
                .route(
                    "/{id}/feuille",
                    web::delete().to(match_sheet_handler::delete_match_sheet),
                ),
        )
        // Recherche globale
        .service(web::scope("/recherche").route("", web::get().to(search_handler::search)))
        // Notifications (compte connecté)
        .service(
            web::scope("/notifications")
                .route("", web::get().to(notification_handler::list_notifications))
                .route("/count", web::get().to(notification_handler::unread_count))
                .route("/{id}/lu", web::post().to(notification_handler::mark_read))
                .route(
                    "/tout-lu",
                    web::post().to(notification_handler::mark_all_read),
                ),
        )
        // Statistiques (analytics)
        .service(
            web::scope("/stats")
                .route("/joueur/{id}", web::get().to(stats_handler::player_stats))
                .route("/club/{id}", web::get().to(stats_handler::club_stats))
                .route(
                    "/competition/{id}",
                    web::get().to(stats_handler::competition_stats),
                ),
        )
        // Championship endpoints
        .service(
            web::scope("/championnats")
                .route("", web::get().to(championship_handler::get_championships))
                .route(
                    "",
                    web::post().to(championship_handler::create_championship),
                )
                .route(
                    "/{id}",
                    web::get().to(championship_handler::get_championship),
                )
                .route(
                    "/{id}",
                    web::put().to(championship_handler::update_championship),
                )
                .route(
                    "/{id}",
                    web::delete().to(championship_handler::delete_championship),
                )
                .route(
                    "/league/{league_id}",
                    web::get().to(championship_handler::get_championships_by_league),
                )
                .route(
                    "/season/{season}",
                    web::get().to(championship_handler::get_championships_by_season),
                )
                .route(
                    "/{id}/start",
                    web::post().to(championship_handler::start_championship),
                )
                .route(
                    "/{id}/next-journee",
                    web::post().to(championship_handler::next_journee),
                )
                .route(
                    "/{id}/classification",
                    web::get().to(championship_handler::get_championship_classification),
                )
                .route(
                    "/{id}/classification",
                    web::put().to(championship_handler::update_championship_classification),
                ),
        )
        // Player endpoints
        .service(
            web::scope("/joueurs")
                .route("", web::get().to(player_handler::get_players))
                .route("", web::post().to(player_handler::create_player))
                .route("/{id}", web::get().to(player_handler::get_player))
                .route("/{id}", web::put().to(player_handler::update_player))
                .route("/{id}", web::delete().to(player_handler::delete_player)),
        )
        // Team endpoints
        .service(
            web::scope("/equipes")
                .route("", web::get().to(team_handler::get_teams))
                .route("", web::post().to(team_handler::create_team))
                .route("/{id}", web::get().to(team_handler::get_team))
                .route("/{id}", web::put().to(team_handler::update_team))
                .route("/{id}", web::delete().to(team_handler::delete_team))
                .route("/{id}/effectif", web::get().to(team_handler::get_effectif))
                .route(
                    "/{id}/joueurs",
                    web::post().to(team_handler::add_team_member),
                )
                .route(
                    "/{id}/joueurs/{player_id}",
                    web::delete().to(team_handler::remove_team_member),
                ),
        )
        // Competition (tournoi/coupe/open) endpoints
        .service(
            web::scope("/competitions")
                .route("", web::get().to(competition_handler::get_competitions))
                .route("", web::post().to(competition_handler::create_competition))
                .route("/{id}", web::get().to(competition_handler::get_competition))
                .route(
                    "/{id}",
                    web::put().to(competition_handler::update_competition),
                )
                .route(
                    "/{id}",
                    web::delete().to(competition_handler::delete_competition),
                )
                .route(
                    "/{id}/inscrire",
                    web::post().to(competition_handler::register_team),
                )
                .route(
                    "/{id}/inscriptions",
                    web::get().to(competition_handler::get_inscriptions),
                )
                .route(
                    "/{id}/inscriptions/{team_id}/confirmer",
                    web::post().to(competition_handler::confirm_inscription),
                )
                .route(
                    "/{id}/generer",
                    web::post().to(competition_handler::generer_calendrier),
                ),
        )
        // News endpoints
        .service(
            web::scope("/actualites")
                .route("", web::get().to(news_handler::get_actualites))
                .route("", web::post().to(news_handler::create_actualite))
                .route("/{id}", web::get().to(news_handler::get_actualite))
                .route("/{id}", web::put().to(news_handler::update_actualite))
                .route("/{id}", web::delete().to(news_handler::delete_actualite)),
        )
        // Division endpoints (espace fédéral)
        .service(
            web::scope("/divisions")
                .route("", web::get().to(division_handler::get_divisions))
                .route("", web::post().to(division_handler::create_division))
                .route("/{id}", web::get().to(division_handler::get_division))
                .route("/{id}", web::delete().to(division_handler::delete_division)),
        )
        // League endpoints (référentiel public, CRUD dans /admin/leagues)
        .service(
            web::scope("/leagues")
                .route("", web::get().to(league_handler::get_leagues))
                .route("/{id}", web::get().to(league_handler::get_league)),
        );
}
