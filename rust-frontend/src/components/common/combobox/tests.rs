use super::*;

fn options() -> Vec<ComboOption> {
    vec![
        ComboOption {
            value: "1".into(),
            label: "La Roche-sur-Yon PC".into(),
        },
        ComboOption {
            value: "2".into(),
            label: "Niort Palet Club".into(),
        },
        ComboOption {
            value: "3".into(),
            label: "Bressuire ASPTT".into(),
        },
    ]
}

#[test]
fn filtre_insensible_a_la_casse_et_aux_espaces() {
    let opts = options();
    assert_eq!(filter_options(&opts, "  niort ").len(), 1);
    assert_eq!(filter_options(&opts, "PALET").len(), 1);
    assert_eq!(filter_options(&opts, "a").len(), 3);
    assert_eq!(filter_options(&opts, "").len(), 3);
    assert_eq!(filter_options(&opts, "   ").len(), 3);
    assert!(filter_options(&opts, "zzz").is_empty());
}
