//! # Laravel Passkey
//!
//! Passkey authentication for Laravel Rust applications.
//!
//! This library provides WebAuthn/passkey support for Laravel Rust applications,
//! inspired by the Python my-auth implementation but built natively for Rust.
//!
//! ## Features
//!
//! - Passkey registration and authentication
//! - WebAuthn support via webauthn-rs-core
//! - In-memory and trait-based storage
//! - User management integration
//! - Security logging

use laravel::foundation::ApplicationBuilder;

pub mod models;
pub mod routes;
pub mod config;
pub mod handlers;
pub mod webauthn;
pub mod store;

pub use config::PasskeyConfig;
pub use models::{PasskeyCredential, User};
pub use webauthn::{RelyingPartyConfig, create_webauthn_core};
pub use store::{MemoryStore, ChallengeStore, CredentialStore};

/// Register passkey routes with the application
pub fn register_passkey_routes(app: ApplicationBuilder) -> ApplicationBuilder {
    app.with_routing(|routing, _| {
        routing.web(routes::web);
    })
}
