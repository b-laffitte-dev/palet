//! Shared types and utilities for Palet Vendéen
//!
//! Le code est réparti en modules par domaine (voir les fichiers de `src/`) ;
//! cette façade ré-exporte toute l'API publique à la racine afin de préserver
//! les chemins `palet_shared::X` ainsi que les chemins serde
//! `crate::serde_option_rfc3339`, `crate::double_option` et `de_option_option`.

#[macro_use]
mod macros;

mod api;
mod championship;
mod club;
mod common;
mod competition;
mod division;
mod federation;
mod match_types;
mod news;
mod player;
mod serde_helpers;
mod team;
mod time_utils;
mod tournament;
mod user;
mod validation;

pub use api::*;
pub use championship::*;
pub use club::*;
pub use common::*;
pub use competition::*;
pub use division::*;
pub use federation::*;
pub use match_types::*;
pub use news::*;
pub use player::*;
pub use serde_helpers::{de_option_option, double_option, serde_option_rfc3339};
pub use team::*;
pub use time_utils::*;
pub use tournament::*;
pub use user::*;
pub use validation::is_valid_email;
