//! Tests de validation des DTOs (emails, mots de passe, divisions,
//! fédérations, championnats, news) et de `slugify`.
//!
//! Déplacés depuis le module inline `#[cfg(test)]` de `src/lib.rs` : ils ne
//! testent que l'API publique de `palet_shared`.

use palet_shared::*;
use time::OffsetDateTime;
use uuid::Uuid;

/// Issue #46 : `CreatePlayerRequest::validated` normalise et valide
/// l'email comme à l'inscription (les joueurs n'avaient aucune validation).
#[test]
fn create_player_request_valide_l_email() {
    let req = |email: &str| CreatePlayerRequest {
        first_name: "Jean".to_string(),
        last_name: "Test".to_string(),
        email: email.to_string(),
        birth_date: OffsetDateTime::now_utc(),
        nationality: "FR".to_string(),
        dominant_hand: DominantHand::Right,
        category: "senior".to_string(),
        club_id: Uuid::nil(),
        license_number: None,
        license_date: None,
    };
    assert_eq!(
        req("  Jean.Test@Example.FR ").validated().unwrap(),
        "jean.test@example.fr"
    );
    for mauvais in ["pas-un-email", "a@b", "@example.fr", "a b@example.fr"] {
        assert!(
            req(mauvais).validated().is_err(),
            "accepté à tort : {mauvais}"
        );
    }
}

/// Issue #49 : validation métier de CreateChampionshipRequest (nom, saison,
/// ligue requis, divisions non vide, total_journees > 0).
#[test]
fn create_championship_request_valide_les_regles() {
    let base = |name: &str, divisions: Vec<String>, tj: i32| CreateChampionshipRequest {
        name: name.to_string(),
        code: None,
        season: "2026-2027".to_string(),
        description: None,
        league_id: Uuid::nil(),
        divisions,
        total_journees: tj,
        journee_duration: None,
        classification_rules: ClassificationRules {
            primary: ClassificationPrimary::Points,
            secondary: ClassificationSecondary::Diff,
            tertiary: ClassificationTertiary::PointsFor,
        },
        organizer_id: Uuid::nil(),
    };
    assert!(base("  Champ 79 ", vec!["D1".to_string()], 10)
        .validated()
        .is_ok());
    assert!(base("", vec!["D1".to_string()], 10).validated().is_err());
    assert!(base("X", vec![], 10).validated().is_err());
    assert!(base("X", vec!["D1".to_string()], 0).validated().is_err());
    assert!(base("X", vec!["D1".to_string()], -5).validated().is_err());
}

/// Issue #50 : CreateNewsRequest::validated refuse titre/contenu vides
/// (après trim) et normalise.
#[test]
fn create_news_request_refuse_titre_ou_contenu_vide() {
    let req = |title: &str, content: &str| CreateNewsRequest {
        title: title.to_string(),
        excerpt: None,
        content: content.to_string(),
        image: None,
        category: "general".to_string(),
        published: false,
    };
    let ok = req("  Un titre  ", "  Du contenu  ").validated().unwrap();
    assert_eq!(ok.title, "Un titre");
    assert_eq!(ok.content, "Du contenu");
    assert!(req("", "contenu").validated().is_err());
    assert!(req("   ", "contenu").validated().is_err());
    assert!(req("titre", "").validated().is_err());
    assert!(req("titre", "  \n ").validated().is_err());
    assert!(req(&"x".repeat(201), "contenu").validated().is_err());
}

/// Issue #41 : validation stricte de l'email à l'inscription
/// (avant : split('@') maison acceptait `xss<script>@example.com`).
#[test]
fn register_request_rejette_les_emails_invalides() {
    let base = |email: &str| RegisterRequest {
        email: email.to_string(),
        password: "Password123!".to_string(),
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
    };
    for mauvais in [
        "xss<script>@example.com",
        "user @example.com", // espace
        "user@exam ple.com", // espace dans le domaine
        "user@ex	ample.com", // contrôle
        "user@example",      // pas de point dans le domaine
        "@example.com",      // partie locale vide
        "user@.com",         // domaine commençant par un point
        "user@example.",     // domaine finissant par un point
        "user@@example.com", // double @
        "user@example..com", // double point
    ] {
        assert!(
            base(mauvais).validated().is_err(),
            "accepté à tort : {mauvais:?}"
        );
    }
}

#[test]
fn register_request_accepte_et_normalise_un_email_valide() {
    let r = RegisterRequest {
        email: "  Jean.DUPONT@Example.FR ".to_string(),
        password: "Password123!".to_string(),
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
    };
    assert_eq!(r.validated().unwrap(), "jean.dupont@example.fr");
}

fn valid_register_request() -> RegisterRequest {
    RegisterRequest {
        email: "Jean.DUPONT@Example.fr".to_string(),
        password: "motdepasse-solide".to_string(),
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
    }
}

#[test]
fn register_request_normalizes_email_and_accepts_valid_input() {
    let email = valid_register_request().validated().expect("valid");
    assert_eq!(email, "jean.dupont@example.fr");
}

#[test]
fn register_request_rejects_invalid_emails() {
    for email in [
        "pas-un-email",
        "@domaine.fr",
        "jean@",
        "jean@domaine",
        "jean@.fr",
    ] {
        let mut req = valid_register_request();
        req.email = email.to_string();
        assert!(req.validated().is_err(), "email rejeté attendu : {email}");
    }
}

#[test]
fn register_request_rejects_short_password_and_empty_names() {
    let mut req = valid_register_request();
    req.password = "court".to_string();
    assert!(req.validated().is_err());

    let mut req = valid_register_request();
    req.first_name = "  ".to_string();
    assert!(req.validated().is_err());
}

fn valid_admin_create_user() -> AdminCreateUserRequest {
    AdminCreateUserRequest {
        email: "  Jean.DUPONT@Example.FR ".to_string(),
        password: "Password123!".to_string(),
        first_name: "Jean".to_string(),
        last_name: "Dupont".to_string(),
        role: UserRole::Joueur,
        club_id: None,
        license_number: None,
        status: None,
    }
}

#[test]
fn admin_create_user_request_valide_et_normalise() {
    let req = valid_admin_create_user();
    assert_eq!(req.validated().unwrap(), "jean.dupont@example.fr");
}

#[test]
fn admin_create_user_request_rejette_email_invalide_ou_password_court() {
    let mut req = valid_admin_create_user();
    req.email = "pas-un-email".to_string();
    assert!(req.validated().is_err());

    let mut req = valid_admin_create_user();
    req.password = "court".to_string();
    assert!(req.validated().is_err());

    let mut req = valid_admin_create_user();
    req.first_name = "   ".to_string();
    assert!(req.validated().is_err());
}

#[test]
fn admin_create_user_request_accepte_tous_les_roles() {
    for role in UserRole::ALL {
        let mut req = valid_admin_create_user();
        req.role = role;
        assert!(req.validated().is_ok(), "rôle {role:?} refusé à tort");
    }
}

#[test]
fn admin_update_user_request_valide_les_champs_fournis_seulement() {
    // vide = aucune validation, tout passe
    assert_eq!(AdminUpdateUserRequest::default().validated().unwrap(), None);

    let req = AdminUpdateUserRequest {
        email: Some(" Nouveau@Example.fr ".to_string()),
        ..Default::default()
    };
    assert_eq!(
        req.validated().unwrap(),
        Some("nouveau@example.fr".to_string())
    );

    let req = AdminUpdateUserRequest {
        password: Some("court".to_string()),
        ..Default::default()
    };
    assert!(req.validated().is_err());

    let req = AdminUpdateUserRequest {
        last_name: Some("  ".to_string()),
        ..Default::default()
    };
    assert!(req.validated().is_err());
}

#[test]
fn create_federation_request_derive_le_slug_du_nom() {
    let req = CreateFederationRequest {
        name: "  Comité Départemental 79 ".to_string(),
        slug: String::new(),
        description: None,
    };
    let (name, slug) = req.validated().unwrap();
    assert_eq!(name, "Comité Départemental 79");
    assert_eq!(slug, "comite-departemental-79");
}

#[test]
fn create_federation_request_normalise_le_slug_fourni_et_rejette_le_nom_vide() {
    let req = CreateFederationRequest {
        name: "FNSMR".to_string(),
        slug: "  Federation Nationale ! ".to_string(),
        description: Some("desc".to_string()),
    };
    assert_eq!(req.validated().unwrap().1, "federation-nationale");

    let req = CreateFederationRequest {
        name: "   ".to_string(),
        slug: "x".to_string(),
        description: None,
    };
    assert!(req.validated().is_err());
}

#[test]
fn update_federation_request_valide_le_slug_si_fourni() {
    let req: UpdateFederationRequest = serde_json::from_str(r#"{"slug":"CDSP 79"}"#).unwrap();
    assert_eq!(req.validated().unwrap(), Some("cdsp-79".to_string()));

    let req: UpdateFederationRequest = serde_json::from_str(r#"{"name":"CDSP"}"#).unwrap();
    assert_eq!(req.validated().unwrap(), None);

    let req: UpdateFederationRequest = serde_json::from_str(r#"{"slug":"!!!"}"#).unwrap();
    assert!(req.validated().is_err());
}

#[test]
fn create_division_request_normalizes_name() {
    let req = CreateDivisionRequest {
        name: " d4 ".to_string(),
        league_id: Uuid::new_v4(),
        season: " 2026-2027 ".to_string(),
    };

    let (name, season) = req.validated().expect("valid");

    assert_eq!(name, "D4");
    assert_eq!(season, "2026-2027");
}

#[test]
fn create_division_request_rejects_empty_name() {
    let req = CreateDivisionRequest {
        name: "   ".to_string(),
        league_id: Uuid::new_v4(),
        season: "2026-2027".to_string(),
    };

    assert!(req.validated().is_err());
}

#[test]
fn create_division_request_rejects_invalid_name() {
    let req = CreateDivisionRequest {
        name: "D!@#".to_string(),
        league_id: Uuid::new_v4(),
        season: "2026-2027".to_string(),
    };

    assert!(req.validated().is_err());
}

#[test]
fn create_division_request_requires_season() {
    let req = CreateDivisionRequest {
        name: "D1".to_string(),
        league_id: Uuid::new_v4(),
        season: "".to_string(),
    };
    assert!(req.validated().is_err());
}

#[test]
fn update_division_request_normalise_le_nom_en_majuscules() {
    let league_id = Uuid::new_v4();
    let req: UpdateDivisionRequest = serde_json::from_value(serde_json::json!({
        "name": " d4 ",
        "league_id": league_id,
        "season": " 2027-2028 "
    }))
    .unwrap();
    let (name, league, season) = req.validated().unwrap();
    assert_eq!(name, Some("D4".to_string()));
    assert_eq!(league, Some(league_id));
    assert_eq!(season, Some("2027-2028".to_string()));

    let req: UpdateDivisionRequest = serde_json::from_str(r#"{"name":"D!"}"#).unwrap();
    assert!(req.validated().is_err());

    // `league_id` est un Uuid : une valeur invalide est rejetée à la
    // désérialisation (400), plus besoin de validation métier dédiée.
    let req: Result<UpdateDivisionRequest, _> =
        serde_json::from_str(r#"{"league_id":"pas-un-uuid"}"#);
    assert!(req.is_err());
}

#[test]
fn slugify_normalise_un_titre() {
    assert_eq!(
        slugify("Championnat de Vendée 2026-2027 !"),
        "championnat-de-vendee-2026-2027"
    );
    assert_eq!(
        slugify("  Coupe des Clubs 79 — édition été  "),
        "coupe-des-clubs-79-edition-ete"
    );
    assert_eq!(slugify("Équipe"), "equipe");
    assert_eq!(slugify("---"), "");
}

// ------------------------------------------------------------------
// Règle métier (migration 0019) : un match est lié à exactement un parent
// — soit un championnat (championship_id), soit un tournoi (tournament_id).
// ------------------------------------------------------------------

fn match_request(championship_id: Option<Uuid>, tournament_id: Option<Uuid>) -> CreateMatchRequest {
    CreateMatchRequest {
        championship_id,
        tournament_id,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        date: OffsetDateTime::now_utc(),
        location: None,
        journee: None,
        phase: None,
        round: None,
        best_of: Some(13),
    }
}

#[test]
fn create_match_request_parent_championnat_seul_valide() {
    let req = match_request(Some(Uuid::new_v4()), None);
    assert!(req.validate_parent().is_ok());
}

#[test]
fn create_match_request_parent_tournoi_seul_valide() {
    let req = match_request(None, Some(Uuid::new_v4()));
    assert!(req.validate_parent().is_ok());
}

#[test]
fn create_match_request_sans_parent_invalide() {
    let req = match_request(None, None);
    let err = req.validate_parent().unwrap_err();
    assert!(err.contains("championnat") || err.contains("tournoi"));
}

#[test]
fn create_match_request_double_parent_invalide() {
    let req = match_request(Some(Uuid::new_v4()), Some(Uuid::new_v4()));
    let err = req.validate_parent().unwrap_err();
    assert!(err.contains("à la fois"));
}

#[test]
fn match_helpers_parent_type() {
    let mut m = Match {
        id: Uuid::new_v4(),
        championship_id: Some(Uuid::new_v4()),
        tournament_id: None,
        journee: None,
        phase: None,
        round: None,
        team1_id: Uuid::new_v4(),
        team2_id: Uuid::new_v4(),
        team1_score: None,
        team2_score: None,
        winner: None,
        manches: None,
        best_of: Some(13),
        current_manche: None,
        current_scores: None,
        status: MatchStatus::Scheduled,
        verified: false,
        verified_by: None,
        verified_at: None,
        date: OffsetDateTime::now_utc(),
        time: None,
        location: None,
        duration: None,
        created_at: OffsetDateTime::now_utc(),
        updated_at: OffsetDateTime::now_utc(),
        started_at: None,
        ended_at: None,
    };
    assert!(m.is_championship_match());
    assert!(!m.is_tournament_match());
    assert_eq!(m.parent_id(), m.championship_id);

    m.championship_id = None;
    m.tournament_id = Some(Uuid::new_v4());
    assert!(!m.is_championship_match());
    assert!(m.is_tournament_match());
    assert_eq!(m.parent_id(), m.tournament_id);
}
