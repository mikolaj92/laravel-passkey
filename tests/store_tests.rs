//! Tests for the store module.

use laravel_passkey::store::{MemoryStore, ChallengeStore, CredentialStore};
use laravel_passkey::webauthn::{ChallengeRecord, ChallengeKind};
use laravel_passkey::models::PasskeyCredential;

#[tokio::test]
async fn test_memory_store_challenge_save_and_pop() {
    let store = MemoryStore::new();
    
    // The store uses composite key format: "key:kind"
    let record = ChallengeRecord {
        challenge: "test_challenge".to_string(),
        kind: ChallengeKind::Registration,
        key: "test_key:registration".to_string(),  // Must match composite key format
        expires_at: (chrono::Utc::now() + chrono::Duration::seconds(300)).to_rfc3339(),
        user_id: Some("user123".to_string()),
    };
    
    // Save challenge
    ChallengeStore::save(&store, record).await.unwrap();
    
    // Pop challenge - key should be just "test_key", kind is Registration
    let popped = store.pop("test_key", ChallengeKind::Registration).await.unwrap();
    assert!(popped.is_some());
    assert_eq!(popped.unwrap().challenge, "test_challenge");
    
    // Pop again should return None
    let popped_again = store.pop("test_key", ChallengeKind::Registration).await.unwrap();
    assert!(popped_again.is_none());
}

#[tokio::test]
async fn test_memory_store_credential_crud() {
    let store = MemoryStore::new();
    
    let credential = PasskeyCredential::new(
        1,
        "cred_123".to_string(),
        "public_key_data".to_string(),
        Some("My Passkey".to_string()),
    );
    
    // Save credential
    CredentialStore::save(&store, credential).await.unwrap();
    
    // Find by user - user_id is stored as i64, so "1" should work
    let creds = store.find_by_user("1").await.unwrap();
    assert_eq!(creds.len(), 1);
    assert_eq!(creds[0].credential_id, "cred_123");
    
    // Find by ID - credential id is 0 (set in new()), so we need to find by user first
    let creds = store.find_by_user("1").await.unwrap();
    if let Some(cred) = creds.first() {
        let found = store.find_by_id(&cred.id.to_string()).await.unwrap();
        assert!(found.is_some());
    }
    
    // Delete
    let creds = store.find_by_user("1").await.unwrap();
    if let Some(cred) = creds.first() {
        let deleted = store.delete(&cred.id.to_string()).await.unwrap();
        assert!(deleted);
    }
    
    // Find after delete
    let creds_after = store.find_by_user("1").await.unwrap();
    assert_eq!(creds_after.len(), 0);
}

#[tokio::test]
async fn test_memory_store_update_sign_count() {
    let store = MemoryStore::new();
    
    let credential = PasskeyCredential::new(
        1,
        "cred_123".to_string(),
        "public_key_data".to_string(),
        None,
    );
    
    CredentialStore::save(&store, credential).await.unwrap();
    
    // Get the credential ID
    let creds = store.find_by_user("1").await.unwrap();
    let cred_id = creds[0].id.to_string();
    
    // Update sign count
    store.update_sign_count(&cred_id, 5).await.unwrap();
    
    // Verify update
    let creds = store.find_by_user("1").await.unwrap();
    assert_eq!(creds[0].sign_count, 5);
    assert!(creds[0].last_used_at.is_some());
}
