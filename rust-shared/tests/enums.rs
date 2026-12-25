//! Tests des enums métier : sérialisation snake_case, `as_str`/`FromStr`,
//! hiérarchie des rôles.
//!
//! Déplacés depuis le module inline `#[cfg(test)]` de `src/lib.rs` : ils ne
//! testent que l'API publique de `palet_shared`.

use palet_shared::*;

/// Issue #37 : MatchStatus doit se parser depuis sa forme snake_case et
/// refuser toute autre valeur avec la liste des valeurs possibles.
#[test]
fn match_status_from_str_accepte_les_valeurs_connues() {
    for (texte, attendu) in [
        ("scheduled", MatchStatus::Scheduled),
        ("in_progress", MatchStatus::InProgress),
        ("completed", MatchStatus::Completed),
        ("postponed", MatchStatus::Postponed),
        ("cancelled", MatchStatus::Cancelled),
        ("disputed", MatchStatus::Disputed),
    ] {
        assert_eq!(texte.parse::<MatchStatus>(), Ok(attendu));
        assert_eq!(attendu.as_str(), texte);
    }
}

#[test]
fn match_status_from_str_refuse_un_statut_inconnu_avec_les_valeurs_possibles() {
    let err = "foobar".parse::<MatchStatus>().unwrap_err();
    assert!(err.contains("foobar"), "{err}");
    for v in [
        "scheduled",
        "in_progress",
        "completed",
        "postponed",
        "cancelled",
        "disputed",
    ] {
        assert!(err.contains(v), "valeurs possibles manquantes dans : {err}");
    }
}

#[test]
fn la_hierarchie_des_roles_est_strictement_croissante() {
    // Fan < Joueur < Club < Federation < SuperAdmin
    assert!(UserRole::Fan < UserRole::Joueur);
    assert!(UserRole::Joueur < UserRole::Club);
    assert!(UserRole::Club < UserRole::Federation);
    assert!(UserRole::Federation < UserRole::SuperAdmin);
    assert_eq!(UserRole::Fan.rank(), 0);
    assert_eq!(UserRole::SuperAdmin.rank(), 4);
    assert_eq!(UserRole::ALL.len(), 5);
}

#[test]
fn at_least_reflete_la_hierarchie() {
    assert!(UserRole::SuperAdmin.at_least(UserRole::Fan));
    assert!(UserRole::SuperAdmin.at_least(UserRole::SuperAdmin));
    assert!(UserRole::Club.at_least(UserRole::Joueur));
    assert!(!UserRole::Fan.at_least(UserRole::Joueur));
    assert!(!UserRole::Federation.at_least(UserRole::SuperAdmin));
}

#[test]
fn seul_le_super_admin_est_super_admin() {
    assert!(UserRole::SuperAdmin.is_super_admin());
    for role in [
        UserRole::Fan,
        UserRole::Joueur,
        UserRole::Club,
        UserRole::Federation,
    ] {
        assert!(!role.is_super_admin());
    }
}

#[test]
fn les_roles_se_serialisent_en_snake_case() {
    assert_eq!(
        serde_json::to_string(&UserRole::SuperAdmin).expect("serialize"),
        "\"super_admin\""
    );
    assert_eq!(
        serde_json::to_string(&UserRole::Joueur).expect("serialize"),
        "\"joueur\""
    );
    let back: UserRole = serde_json::from_str("\"federation\"").expect("deserialize");
    assert_eq!(back, UserRole::Federation);
}

#[test]
fn registration_status_serializes_snake_case() {
    let status = RegistrationStatus::Waitlist;
    assert_eq!(serde_json::to_string(&status).unwrap(), "\"waitlist\"");
    let back: RegistrationStatus = serde_json::from_str("\"confirmed\"").unwrap();
    assert_eq!(back, RegistrationStatus::Confirmed);
}

#[test]
fn tous_les_enums_metier_ont_as_str_from_str_et_serde_coherents() {
    macro_rules! check {
        ($ty:ty) => {{
            assert!(!<$ty>::ALL.is_empty(), "{} vide", stringify!($ty));
            for v in <$ty>::ALL {
                let s = v.as_str();
                assert_eq!(s.parse::<$ty>(), Ok(v.clone()), "round-trip {s}");
                assert_eq!(
                    serde_json::to_string(v).unwrap(),
                    format!("\"{s}\""),
                    "serde snake_case de {}",
                    stringify!($ty)
                );
            }
        }};
    }
    check!(DominantHand);
    check!(ClubStatus);
    check!(PlayerStatus);
    check!(LicenseStatus);
    check!(TeamStatus);
    check!(CompetitionType);
    check!(CompetitionCategory);
    check!(CompetitionMaterial);
    check!(CompetitionStatus);
    check!(CompetitionFormat);
    check!(PointsType);
    check!(MatchWinner);
    check!(TeamMemberRole);
    check!(RegistrationStatus);
    check!(AvailabilityStatus);
    check!(ClassificationPrimary);
    check!(ClassificationSecondary);
    check!(ClassificationTertiary);
}
