//! In-memory storage implementation for challenges and credentials.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use async_trait::async_trait;
use chrono::{Utc, DateTime};

use crate::webauthn::{ChallengeRecord, ChallengeKind};
use crate::models::PasskeyCredential;
use super::traits::{ChallengeStore, CredentialStore};

/// In-memory store for challenges and credentials.
#[derive(Clone)]
pub struct MemoryStore {
    challenges: Arc<RwLock<HashMap<String, ChallengeRecord>>>,
    credentials: Arc<RwLock<Vec<PasskeyCredential>>>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    /// Create a new empty memory store.
    pub fn new() -> Self {
        Self {
            challenges: Arc::new(RwLock::new(HashMap::new())),
            credentials: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

#[async_trait]
impl ChallengeStore for MemoryStore {
    async fn save(&self, record: ChallengeRecord) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut challenges = self.challenges.write().await;
        challenges.insert(record.key.clone(), record);
        Ok(())
    }

    async fn pop(&self, key: &str, kind: ChallengeKind) -> Result<Option<ChallengeRecord>, Box<dyn std::error::Error + Send + Sync>> {
        let mut challenges = self.challenges.write().await;
        let composite_key = format!("{}:{}", key, kind_as_str(kind));
        
        if let Some(record) = challenges.remove(&composite_key) {
            // Check expiration
            let expires_at = DateTime::parse_from_rfc3339(&record.expires_at)?;
            if expires_at < Utc::now() {
                return Ok(None);
            }
            return Ok(Some(record));
        }
        
        Ok(None)
    }

    async fn cleanup_expired(&self) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        let mut challenges = self.challenges.write().await;
        let before = challenges.len();
        
        challenges.retain(|_, record| {
            match DateTime::parse_from_rfc3339(&record.expires_at) {
                Ok(expires_at) => expires_at >= Utc::now(),
                Err(_) => false,
            }
        });
        
        Ok(before - challenges.len())
    }
}

#[async_trait]
impl CredentialStore for MemoryStore {
    async fn save(&self, credential: PasskeyCredential) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut credentials = self.credentials.write().await;
        credentials.push(credential);
        Ok(())
    }

    async fn find_by_user(&self, user_id: &str) -> Result<Vec<PasskeyCredential>, Box<dyn std::error::Error + Send + Sync>> {
        let credentials = self.credentials.read().await;
        let user_id_num: i64 = user_id.parse().unwrap_or(0);
        let result: Vec<PasskeyCredential> = credentials
            .iter()
            .filter(|c| c.user_id == user_id_num)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<PasskeyCredential>, Box<dyn std::error::Error + Send + Sync>> {
        let credentials = self.credentials.read().await;
        let id_num: i64 = id.parse().unwrap_or(0);
        Ok(credentials.iter().find(|c| c.id == id_num).cloned())
    }

    async fn delete(&self, id: &str) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        let mut credentials = self.credentials.write().await;
        let id_num: i64 = id.parse().unwrap_or(0);
        let before = credentials.len();
        credentials.retain(|c| c.id != id_num);
        Ok(credentials.len() < before)
    }

    async fn update_sign_count(&self, id: &str, new_count: u32) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut credentials = self.credentials.write().await;
        let id_num: i64 = id.parse().unwrap_or(0);
        if let Some(cred) = credentials.iter_mut().find(|c| c.id == id_num) {
            cred.sign_count = new_count as i32;
            cred.last_used_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
            cred.updated_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
        }
        Ok(())
    }
}

fn kind_as_str(kind: ChallengeKind) -> &'static str {
    match kind {
        ChallengeKind::Registration => "registration",
        ChallengeKind::Authentication => "authentication",
    }
}
