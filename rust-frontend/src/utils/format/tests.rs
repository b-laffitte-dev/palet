use super::*;
use time::macros::datetime;

#[test]
fn year_of_renvoie_l_annee() {
    let date = datetime!(2026-11-22 12:00:00 UTC);
    assert_eq!(year_of(&date), 2026);
}

#[test]
fn season_starts_in_july() {
    let july = datetime!(2026-07-01 12:00:00 UTC);
    assert_eq!(current_season(&july), "2026-2027");
}

#[test]
fn season_in_autumn_and_winter() {
    let november = datetime!(2026-11-08 12:00:00 UTC);
    assert_eq!(current_season(&november), "2026-2027");
    let january = datetime!(2027-01-15 12:00:00 UTC);
    assert_eq!(current_season(&january), "2026-2027");
}

#[test]
fn season_before_july_belongs_to_previous_year() {
    let june = datetime!(2026-06-30 12:00:00 UTC);
    assert_eq!(current_season(&june), "2025-2026");
}
