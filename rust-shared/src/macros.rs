//! Macros partagées du crate.
//!
//! Déclarée avec `#[macro_use]` dans `lib.rs` avant les autres modules :
//! `impl_str_enum!` est ainsi utilisable dans tous les modules de domaine.

/// Implémente pour un enum métier sérialisé en `snake_case` : la liste
/// `ALL`, `as_str()` et `FromStr` — utilisés par les listes déroulantes de
/// l'espace super admin et les formulaires.
macro_rules! impl_str_enum {
    ($ty:ty; $($variant:ident => $s:literal),+ $(,)?) => {
        impl $ty {
            /// Toutes les variantes (listes déroulantes).
            pub const ALL: &'static [Self] = &[$(<$ty>::$variant),+];

            /// Nom sérialisé snake_case (ex. `in_progress`).
            #[must_use]
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(<$ty>::$variant => $s),+
                }
            }
        }

        impl std::str::FromStr for $ty {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($s => Ok(<$ty>::$variant),)+
                    other => Err(format!("valeur inconnue : {other}")),
                }
            }
        }
    };
}
