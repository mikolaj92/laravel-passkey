use serde::{Deserialize, Serialize};

/// Configuration for passkey functionality
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasskeyConfig {
    /// Whether passkeys are enabled
    pub enabled: bool,
    /// Relying party ID (domain name)
    pub rp_id: String,
    /// Relying party name
    pub rp_name: String,
    /// Origin URLs
    pub origins: Vec<String>,
    /// Whether to require user verification
    pub require_user_verification: bool,
    /// Whether to allow usernameless login
    pub allow_usernameless: bool,
}

impl Default for PasskeyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            rp_id: "localhost".to_string(),
            rp_name: "Laravel Passkey".to_string(),
            origins: vec!["http://localhost:3000".to_string()],
            require_user_verification: true,
            allow_usernameless: false,
        }
    }
}
