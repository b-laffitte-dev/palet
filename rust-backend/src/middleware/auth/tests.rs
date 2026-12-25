use super::*;
use crate::services::auth_service::Claims;

fn claims(role: UserRole, club_id: Option<Uuid>) -> Claims {
    Claims {
        sub: Uuid::new_v4().to_string(),
        email: "test@example.fr".to_string(),
        role,
        club_id: club_id.map(|c| c.to_string()),
        token_type: "access".to_string(),
        iat: 0,
        exp: 0,
    }
}

#[test]
fn check_club_scope_fan_avec_club_id_forge_refuse() {
    // Régression issue #33 : un fan avec un club_id forgé ne doit pas
    // accéder au détail d'un club.
    let club = Uuid::new_v4();
    for role in [UserRole::Fan, UserRole::Joueur] {
        let res = check_club_scope(&claims(role, Some(club)), club);
        assert!(
            matches!(res, Err(AuthError::Forbidden(_))),
            "{role:?} avec club_id forgé doit être refusé"
        );
    }
}

#[test]
fn check_club_scope_club_manager_autorise_son_propre_club() {
    let mon_club = Uuid::new_v4();
    let autre = Uuid::new_v4();
    assert!(check_club_scope(&claims(UserRole::Club, Some(mon_club)), mon_club).is_ok());
    let res = check_club_scope(&claims(UserRole::Club, Some(mon_club)), autre);
    assert!(matches!(res, Err(AuthError::Forbidden(_))));
    // club manager sans club rattaché : refusé aussi
    let res = check_club_scope(&claims(UserRole::Club, None), mon_club);
    assert!(matches!(res, Err(AuthError::Forbidden(_))));
}

#[test]
fn check_club_scope_federation_et_super_admin_passent_partout() {
    let club = Uuid::new_v4();
    assert!(check_club_scope(&claims(UserRole::Federation, None), club).is_ok());
    assert!(check_club_scope(&claims(UserRole::SuperAdmin, None), club).is_ok());
}
