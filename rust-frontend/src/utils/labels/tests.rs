use super::*;

#[test]
fn all_variants_have_a_label() {
    let statuses = [
        CompetitionStatus::Pending,
        CompetitionStatus::Registration,
        CompetitionStatus::InProgress,
        CompetitionStatus::Completed,
        CompetitionStatus::Cancelled,
    ];
    for s in statuses {
        assert!(!competition_status_label(&s).is_empty());
    }

    let types = [
        CompetitionType::Championship,
        CompetitionType::Tournament,
        CompetitionType::Cup,
        CompetitionType::Friendly,
    ];
    for t in types {
        assert!(!competition_type_label(&t).is_empty());
    }

    let results = [MatchResult::Win, MatchResult::Draw, MatchResult::Loss];
    assert_eq!(
        results.iter().map(match_result_letter).collect::<Vec<_>>(),
        vec!['V', 'N', 'D']
    );

    let regs = [
        RegistrationStatus::Pending,
        RegistrationStatus::Confirmed,
        RegistrationStatus::Waitlist,
        RegistrationStatus::Cancelled,
    ];
    for r in regs {
        assert!(!registration_status_label(&r).is_empty());
    }
}

#[test]
fn chaque_role_a_un_libelle() {
    for role in palet_shared::UserRole::ALL {
        assert!(!role_label(&role).is_empty(), "{role:?} sans libellé");
    }
    assert_eq!(
        role_label(&palet_shared::UserRole::SuperAdmin),
        "Super admin"
    );
}

#[test]
fn les_categories_d_articles_ont_un_libelle() {
    assert_eq!(news_category_label("championnat"), "Championnat");
    assert_eq!(news_category_label("tournoi"), "Tournoi");
    assert_eq!(news_category_label("coupe"), "Coupe");
    assert_eq!(news_category_label("reglement"), "Règlement");
    assert_eq!(news_category_label("general"), "Général");
    assert_eq!(news_category_label("vie-du-club"), "Vie-du-club");
    assert_eq!(news_category_label(""), "");
}

#[test]
fn les_gards_de_role_suivent_la_hierarchie() {
    use palet_shared::UserRole;
    assert!(is_match_official(&UserRole::Federation));
    assert!(is_match_official(&UserRole::SuperAdmin));
    assert!(!is_match_official(&UserRole::Club));
    assert!(is_club_manager(&UserRole::Club));
    assert!(!is_club_manager(&UserRole::Joueur));
    assert!(is_super_admin(&UserRole::SuperAdmin));
    assert!(!is_super_admin(&UserRole::Federation));
}

fn division(name: &str) -> Division {
    let now = time::OffsetDateTime::now_utc();
    Division {
        id: uuid::Uuid::new_v4(),
        name: name.to_string(),
        league: "Deux-Sèvres".to_string(),
        season: "2026-2027".to_string(),
        position: 1,
        created_at: now,
        updated_at: now,
    }
}

#[test]
fn divisions_label_joint_les_noms_par_virgule() {
    assert_eq!(divisions_label(&[]), "");
    assert_eq!(divisions_label(&[division("D1")]), "D1");
    assert_eq!(
        divisions_label(&[division("D1"), division("D2"), division("D3")]),
        "D1, D2, D3"
    );
}
