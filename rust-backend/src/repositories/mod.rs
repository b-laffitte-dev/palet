//! Repositories module for database operations
//!
//! This module contains all database repository implementations
//! for the Palet Vendéen application.

pub mod availability_repository;
pub mod championship_repository;
pub mod club_repository;
pub mod competition_repository;
pub mod division_repository;
pub mod enum_conv;
pub mod federation_repository;
pub mod match_repository;
pub mod match_sheet_repository;
pub mod news_repository;
pub mod notification_repository;
pub mod player_repository;
pub mod team_repository;
#[cfg(test)]
pub mod test_mocks;
pub mod user_repository;
