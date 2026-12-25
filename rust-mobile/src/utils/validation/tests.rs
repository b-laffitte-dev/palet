use super::*;

#[test]
fn validate_email_utilise_la_regle_stricte_partagee() {
    let cases = [
        "player@example.fr",
        "a@b",
        "pas-un-email",
        "@.",
        "a @b.fr",
        "a@@b.fr",
        "player@example",
        "player@example.",
    ];

    for email in cases {
        assert_eq!(
            validate_email(email),
            palet_shared::is_valid_email(email),
            "divergence pour {email}"
        );
    }

    assert!(validate_email("player@example.fr"));
    assert!(!validate_email("@."));
    assert!(!validate_email("a @b.fr"));
    assert!(!validate_email("a@@b.fr"));
}
