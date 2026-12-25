//! Traits et types transverses partagés par plusieurs domaines.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// Trait for identifiable entities
pub trait Identifiable {
    fn id(&self) -> &Uuid;
}

/// Trait for timestamped entities
pub trait Timestamped {
    fn created_at(&self) -> &OffsetDateTime;
    fn updated_at(&self) -> &OffsetDateTime;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema, PartialEq)]
pub struct SocialLinks {
    pub facebook: Option<String>,
    pub twitter: Option<String>,
    pub instagram: Option<String>,
}
