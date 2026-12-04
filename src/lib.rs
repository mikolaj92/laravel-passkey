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
//! - WebAuthn support
//! - User management integration
//! - Session management
//! - Security logging

use laravel::foundation::ApplicationBuilder;

pub mod models;
pub mod routes;
pub mod config;
pub mod handlers;

pub use config::PasskeyConfig;
pub use models::{PasskeyCredential, User};

/// Register passkey routes with the application
pub fn register_passkey_routes(app: ApplicationBuilder) -> ApplicationBuilder {
    app.with_routing(|routing, _| {
        routing.web(routes::web);
    })
}
