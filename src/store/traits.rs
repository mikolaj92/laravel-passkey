//! Traits for challenge and credential storage.

use async_trait::async_trait;
use crate::webauthn::{ChallengeRecord, ChallengeKind};
use crate::models::PasskeyCredential;

/// Trait for storing and retrieving WebAuthn challenges.
#[async_trait]
pub trait ChallengeStore: Send + Sync {
    /// Save a challenge record.
    async fn save(&self, record: ChallengeRecord) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    
    /// Get a challenge by key and kind, removing it from storage.
    async fn pop(&self, key: &str, kind: ChallengeKind) -> Result<Option<ChallengeRecord>, Box<dyn std::error::Error + Send + Sync>>;
    
    /// Remove expired challenges.
    async fn cleanup_expired(&self) -> Result<usize, Box<dyn std::error::Error + Send + Sync>>;
}

/// Trait for storing and retrieving passkey credentials.
#[async_trait]
pub trait CredentialStore: Send + Sync {
    /// Save a credential for a user.
    async fn save(&self, credential: PasskeyCredential) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    
    /// Get all credentials for a user.
    async fn find_by_user(&self, user_id: &str) -> Result<Vec<PasskeyCredential>, Box<dyn std::error::Error + Send + Sync>>;
    
    /// Find a credential by ID.
    async fn find_by_id(&self, id: &str) -> Result<Option<PasskeyCredential>, Box<dyn std::error::Error + Send + Sync>>;
    
    /// Delete a credential.
    async fn delete(&self, id: &str) -> Result<bool, Box<dyn std::error::Error + Send + Sync>>;
    
    /// Update a credential's sign count.
    async fn update_sign_count(&self, id: &str, new_count: u32) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}
