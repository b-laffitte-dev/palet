//! Mocks de repositories pour les tests unitaires du backend.
//!
//! Ce module est déclaré avec `#[cfg(test)]` dans `repositories/mod.rs` :
//! il ne fait pas partie de l'API de production. Chaque sous-module
//! contient le mock d'un repository, sorti de son fichier de production.

pub mod championship_repository;
pub mod club_repository;
pub mod match_repository;
pub mod player_repository;
pub mod team_repository;
