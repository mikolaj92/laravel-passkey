# Laravel Passkey

Passkey authentication for Laravel Rust applications.

## Overview

Laravel Passkey provides WebAuthn/passkey support for Laravel Rust applications. It's inspired by the Python my-auth implementation but built natively for Rust with the latest Laravel Rust framework.

## Features

- ✅ Passkey registration and authentication
- ✅ WebAuthn support
- ✅ User management integration
- ✅ Session management
- ✅ Security logging
- ✅ Compatible with Laravel Rust 0.2.0

## Installation

Add this to your Cargo.toml:

```toml
[dependencies]
laravel-passkey = "0.1.0"
```

## Usage

### Basic Setup

```rust
use laravel_passkey::register_passkey_routes;
use laravel::Application;

fn main() {
    let app = Application::configure()
        .with_providers(|providers| {
            // Add your providers here
        })
        .with_config(|config, _| {
            // Configure your app
        })
        .with_routing(|routing, _| {
            // Register passkey routes
            routing.web(|route| {
                register_passkey_routes(route);
            });
        });
    
    app.run();
}
```

### Configuration

```rust
use laravel_passkey::PasskeyConfig;

// Configure passkey settings
let config = PasskeyConfig {
    enabled: true,
    rp_id: "yourdomain.com".to_string(),
    rp_name: "Your App".to_string(),
    origins: vec!["https://yourdomain.com".to_string()],
};
```

### API Endpoints

The library provides these endpoints:

- `POST /passkey/register/start` - Start passkey registration
- `POST /passkey/register/finish` - Complete passkey registration
- `POST /passkey/authenticate/start` - Start passkey authentication
- `POST /passkey/authenticate/finish` - Complete passkey authentication
- `GET /passkey/credentials` - List user's passkeys
- `DELETE /passkey/credentials/{id}` - Delete a passkey

## Database Schema

The library expects these tables:

### users
```sql
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    email_verified_at TIMESTAMP NULL,
    password VARCHAR(255) NULL,
    remember_token VARCHAR(100) NULL,
    created_at TIMESTAMP NULL,
    updated_at TIMESTAMP NULL
);
```

### passkey_credentials
```sql
CREATE TABLE passkey_credentials (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL,
    credential_id VARCHAR(255) UNIQUE NOT NULL,
    public_key TEXT NOT NULL,
    sign_count INTEGER DEFAULT 0,
    name VARCHAR(255) NULL,
    last_used_at TIMESTAMP NULL,
    created_at TIMESTAMP NULL,
    updated_at TIMESTAMP NULL
);
```

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Documentation

```bash
cargo doc --open
```

## Contributing

1. Fork the repository
2. Create your feature branch
3. Commit your changes
4. Push to the branch
5. Open a Pull Request

## License

This project is licensed under the MIT License.

## Acknowledgments

- Inspired by the Python my-auth implementation
- Built for Laravel Rust framework
- Uses WebAuthn standards for passkey authentication
