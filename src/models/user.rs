use serde::{Deserialize, Serialize};

/// User model for passkey authentication
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub verified: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl User {
    /// Convert user to JSON for sharing with frontend
    pub fn shared(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "name": self.name,
            "email": self.email,
            "emailVerified": self.verified,
            "createdAt": self.created_at,
        })
    }
}
