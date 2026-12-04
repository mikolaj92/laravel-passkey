use serde::{Deserialize, Serialize};

/// Passkey credential model
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PasskeyCredential {
    pub id: i64,
    pub user_id: i64,
    pub credential_id: String,
    pub public_key: String,
    pub sign_count: i32,
    pub name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub last_used_at: Option<String>,
}

impl PasskeyCredential {
    /// Create a new credential
    pub fn new(user_id: i64, credential_id: String, public_key: String, name: Option<String>) -> Self {
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        Self {
            id: 0, // Will be set by database
            user_id,
            credential_id,
            public_key,
            sign_count: 0,
            name,
            created_at: Some(now.clone()),
            updated_at: Some(now),
            last_used_at: None,
        }
    }

    /// Update sign count after successful authentication
    pub fn update_sign_count(&mut self, new_count: i32) {
        self.sign_count = new_count;
        self.last_used_at = Some(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
        self.updated_at = Some(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    }
}
