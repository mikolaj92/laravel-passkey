//! WebAuthn core operations for passkey authentication.
//!
//! Provides challenge generation, registration/authentication options,
//! and credential verification using webauthn-rs-core.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use webauthn_rs_core::{
    WebauthnCore,
    proto::{
        CredentialID,
        RegistrationState,
        AuthenticationState,
        AuthenticationResult,
        RegisterPublicKeyCredential,
        PublicKeyCredential,
        Credential,
        UserVerificationPolicy,
    },
    error::WebauthnError,
};

/// Challenge kinds for WebAuthn operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChallengeKind {
    Registration,
    Authentication,
}

/// Configuration for WebAuthn relying party
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelyingPartyConfig {
    pub rp_id: String,
    pub rp_name: String,
    pub origins: Vec<String>,
}

/// Challenge record for WebAuthn operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChallengeRecord {
    pub challenge: String,
    pub kind: ChallengeKind,
    pub key: String,
    pub expires_at: String,
    pub user_id: Option<String>,
}

/// Encode bytes to base64url
pub fn bytes_to_b64url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Decode base64url to bytes
pub fn b64url_to_bytes(b64: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    URL_SAFE_NO_PAD.decode(b64).map_err(|e| e.into())
}

/// Create WebauthnCore from config
pub fn create_webauthn_core(config: &RelyingPartyConfig) -> WebauthnCore {
    let origins: Vec<url::Url> = config.origins.iter()
        .filter_map(|o| url::Url::parse(o).ok())
        .collect();
    
    WebauthnCore::new_unsafe_experts_only(
        &config.rp_name,
        &config.rp_id,
        origins,
        Duration::from_secs(300), // 5 minute timeout
        Some(false), // allow_subdomains_origin
        Some(false), // allow_any_port
    )
}

/// Generate registration challenge for a user
pub fn generate_registration_challenge(
    webauthn: &WebauthnCore,
    user_id: &[u8],
    user_name: &str,
    user_display_name: &str,
) -> Result<(serde_json::Value, RegistrationState), WebauthnError> {
    let builder = webauthn.new_challenge_register_builder(
        user_id,
        user_name,
        user_display_name,
    )?;
    
    let (challenge, state) = webauthn.generate_challenge_register(builder)?;
    Ok((serde_json::to_value(challenge)?, state))
}

/// Generate authentication challenge for credentials
pub fn generate_authentication_challenge(
    webauthn: &WebauthnCore,
    credentials: Vec<Credential>,
    policy: Option<UserVerificationPolicy>,
) -> Result<(serde_json::Value, AuthenticationState), WebauthnError> {
    let builder = webauthn.new_challenge_authenticate_builder(credentials, policy)?;
    let (challenge, state) = webauthn.generate_challenge_authenticate(builder)?;
    Ok((serde_json::to_value(challenge)?, state))
}

/// Verify registration response and return Credential
pub fn verify_registration(
    webauthn: &WebauthnCore,
    reg: &RegisterPublicKeyCredential,
    state: &RegistrationState,
) -> Result<Credential, WebauthnError> {
    webauthn.register_credential(reg, state, None)
}

/// Verify authentication response and return AuthenticationResult
pub fn verify_authentication(
    webauthn: &WebauthnCore,
    rsp: &PublicKeyCredential,
    state: &AuthenticationState,
) -> Result<AuthenticationResult, WebauthnError> {
    webauthn.authenticate_credential(rsp, state)
}
