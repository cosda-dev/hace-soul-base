//! Identity Management for Soul Base Layer
//!
//! This module handles actor identification and profiling within the HACE ecosystem.

use serde::{Deserialize, Serialize};

/// Unique identifier for an actor in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActorId(pub u128);

impl ActorId {
    /// Creates a new ActorId from a u128 value
    pub fn new(id: u128) -> Self {
        ActorId(id)
    }

    /// Returns the underlying u128 value
    pub fn as_u128(&self) -> u128 {
        self.0
    }
}

impl From<u128> for ActorId {
    fn from(id: u128) -> Self {
        ActorId::new(id)
    }
}

impl From<ActorId> for u128 {
    fn from(actor_id: ActorId) -> u128 {
        actor_id.0
    }
}

/// Profile information for an actor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorProfile {
    pub id: ActorId,
    pub name: String,
    pub authority_level: u8,
    pub scope_branch: String,
    pub energy_cap: u64,
    pub priority_weight: u8,
}

impl ActorProfile {
    /// Creates a new ActorProfile
    pub fn new(
        id: ActorId,
        name: String,
        authority_level: u8,
        scope_branch: String,
        energy_cap: u64,
        priority_weight: u8,
    ) -> Self {
        Self {
            id,
            name,
            authority_level,
            scope_branch,
            energy_cap,
            priority_weight,
        }
    }
}