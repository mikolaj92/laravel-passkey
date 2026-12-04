//! Storage layer for passkey challenges and credentials.
//!
//! Provides in-memory storage for challenges and a trait-based
//! interface for credential persistence.

pub mod memory;
pub mod traits;

pub use memory::MemoryStore;
pub use traits::{ChallengeStore, CredentialStore};
