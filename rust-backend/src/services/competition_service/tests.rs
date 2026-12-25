use super::*;

fn ids(n: usize) -> Vec<Uuid> {
    (0..n).map(|_| Uuid::new_v4()).collect()
}

#[test]
fn round_robin_4_equipes_donne_6_matchs_uniques_3_par_equipe() {
    let teams = ids(4);
    let pairs = round_robin_pairs(&teams);
    assert_eq!(pairs.len(), 6);
    let mut seen = std::collections::HashSet::new();
    for (a, b) in &pairs {
        assert!(teams.contains(a) && teams.contains(b));
        assert_ne!(a, b);
        let key = if a < b { (*a, *b) } else { (*b, *a) };
        assert!(seen.insert(key), "match en double : {a} vs {b}");
    }
    for t in &teams {
        let played = pairs.iter().filter(|(a, b)| a == t || b == t).count();
        assert_eq!(played, 3);
    }
}

#[test]
fn round_robin_3_equipes_avec_bye_donne_3_matchs() {
    let teams = ids(3);
    let pairs = round_robin_pairs(&teams);
    assert_eq!(pairs.len(), 3);
    for (a, b) in &pairs {
        assert_ne!(a, &Uuid::nil());
        assert_ne!(b, &Uuid::nil());
    }
}

#[test]
fn round_robin_5_equipes_donne_10_matchs_4_par_equipe() {
    let teams = ids(5);
    let pairs = round_robin_pairs(&teams);
    assert_eq!(pairs.len(), 10);
    for t in &teams {
        let played = pairs.iter().filter(|(a, b)| a == t || b == t).count();
        assert_eq!(played, 4);
    }
}

#[test]
fn round_robin_moins_de_2_equipes_ne_genere_rien() {
    assert!(round_robin_pairs(&[]).is_empty());
    assert!(round_robin_pairs(&ids(1)).is_empty());
}
