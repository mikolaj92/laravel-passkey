//! Tests for the webauthn module.

use laravel_passkey::webauthn::{
    RelyingPartyConfig,
    create_webauthn_core,
    bytes_to_b64url,
    b64url_to_bytes,
};

#[test]
fn test_base64url_encoding() {
    let data = b"hello world";
    let encoded = bytes_to_b64url(data);
    assert_eq!(encoded, "aGVsbG8gd29ybGQ");
    
    let decoded = b64url_to_bytes(&encoded).unwrap();
    assert_eq!(decoded, data);
}

#[test]
fn test_webauthn_core_creation() {
    let config = RelyingPartyConfig {
        rp_id: "localhost".to_string(),
        rp_name: "Test App".to_string(),
        origins: vec!["http://localhost:3000".to_string()],
    };
    
    let webauthn = create_webauthn_core(&config);
    assert_eq!(webauthn.get_allowed_origins().len(), 1);
}
