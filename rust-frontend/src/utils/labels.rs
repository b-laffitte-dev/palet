//! Libellés français des enums partagés (affichage uniquement).
//!
//! Pure Rust, donc testable hors navigateur.

use palet_shared::{
    CompetitionCategory, CompetitionFormat, CompetitionMaterial, CompetitionStatus,
    CompetitionType, MatchResult, MatchStatus, RegistrationStatus, TeamClassificationStatus,
    TeamMemberRole,
};

pub fn competition_status_label(s: &CompetitionStatus) -> &'static str {
    match s {
        CompetitionStatus::Pending => "À venir",
        CompetitionStatus::Registration => "Inscriptions ouvertes",
        CompetitionStatus::InProgress => "En cours",
        CompetitionStatus::Completed => "Terminée",
        CompetitionStatus::Cancelled => "Annulée",
    }
}

pub fn competition_type_label(t: &CompetitionType) -> &'static str {
    match t {
        CompetitionType::Championship => "Championnat",
        CompetitionType::Tournament => "Tournoi",
        CompetitionType::Cup => "Coupe",
        CompetitionType::Friendly => "Amical",
    }
}

pub fn competition_category_label(c: &CompetitionCategory) -> &'static str {
    match c {
        CompetitionCategory::Individual => "Individuel",
        CompetitionCategory::Doublette => "Doublette",
        CompetitionCategory::Triplette => "Triplette",
    }
}

pub fn competition_material_label(m: &CompetitionMaterial) -> &'static str {
    match m {
        CompetitionMaterial::Fonte => "Fonte",
        CompetitionMaterial::Laiton => "Laiton",
        CompetitionMaterial::Bois => "Bois",
        CompetitionMaterial::Mixte => "Mixte",
    }
}

pub fn competition_format_label(f: &CompetitionFormat) -> &'static str {
    match f {
        CompetitionFormat::RoundRobin => "Toutes contre toutes",
        CompetitionFormat::League => "Ligue",
        CompetitionFormat::Groups => "Poules",
        CompetitionFormat::Knockout => "Élimination directe",
    }
}

pub fn match_status_label(s: &MatchStatus) -> &'static str {
    match s {
        MatchStatus::Scheduled => "Programmé",
        MatchStatus::InProgress => "En cours",
        MatchStatus::Completed => "Terminé",
        MatchStatus::Postponed => "Reporté",
        MatchStatus::Cancelled => "Annulé",
        MatchStatus::Disputed => "Contesté",
    }
}

/// Lettre de forme pour le classement : V / N / D.
pub fn match_result_letter(r: &MatchResult) -> char {
    match r {
        MatchResult::Win => 'V',
        MatchResult::Draw => 'N',
        MatchResult::Loss => 'D',
    }
}

pub fn registration_status_label(s: &RegistrationStatus) -> &'static str {
    match s {
        RegistrationStatus::Pending => "En attente",
        RegistrationStatus::Confirmed => "Confirmée",
        RegistrationStatus::Waitlist => "Liste d'attente",
        RegistrationStatus::Cancelled => "Annulée",
    }
}

pub fn classification_status_label(s: &TeamClassificationStatus) -> &'static str {
    match s {
        TeamClassificationStatus::Qualified => "Qualifié",
        TeamClassificationStatus::Barrage => "Barrage",
        TeamClassificationStatus::Relegated => "Relégué",
        TeamClassificationStatus::Safe => "Maintenu",
    }
}

pub fn team_member_role_label(r: &TeamMemberRole) -> &'static str {
    match r {
        TeamMemberRole::Captain => "Capitaine",
        TeamMemberRole::Member => "Membre",
    }
}

/// Libellé français d'un rôle utilisateur (hiérarchie Fan → SuperAdmin).
pub fn role_label(role: &palet_shared::UserRole) -> &'static str {
    match role {
        palet_shared::UserRole::Fan => "Fan",
        palet_shared::UserRole::Joueur => "Joueur",
        palet_shared::UserRole::Club => "Club",
        palet_shared::UserRole::Federation => "Fédération",
        palet_shared::UserRole::SuperAdmin => "Super admin",
    }
}

/// Vrai si le rôle peut officier sur les matchs (fédération ou super admin).
pub fn is_match_official(role: &palet_shared::UserRole) -> bool {
    role.at_least(palet_shared::UserRole::Federation)
}

/// Vrai si le rôle peut gérer un club (club, fédération ou super admin).
pub fn is_club_manager(role: &palet_shared::UserRole) -> bool {
    role.at_least(palet_shared::UserRole::Club)
}

/// Vrai pour le super admin (accès total + gestion RBAC).
pub fn is_super_admin(role: &palet_shared::UserRole) -> bool {
    role.is_super_admin()
}

/// Libellé français d'un statut de compte.
pub fn user_status_label(status: &palet_shared::UserStatus) -> &'static str {
    match status {
        palet_shared::UserStatus::Active => "Actif",
        palet_shared::UserStatus::Inactive => "Inactif",
        palet_shared::UserStatus::Suspended => "Suspendu",
        palet_shared::UserStatus::Banned => "Banni",
    }
}

#[cfg(test)]
mod tests {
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
}
