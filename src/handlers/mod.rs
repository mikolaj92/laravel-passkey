//! Request handlers for passkey endpoints.

use laravel::http::{Request, Response};
use serde_json::json;

/// Start passkey registration
pub async fn start_registration(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"status": "registration_started"}).to_string()))
}

/// Finish passkey registration
pub async fn finish_registration(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"status": "registration_completed"}).to_string()))
}

/// Start passkey authentication
pub async fn start_authentication(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"status": "authentication_started"}).to_string()))
}

/// Finish passkey authentication
pub async fn finish_authentication(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"status": "authentication_completed"}).to_string()))
}

/// List user's passkey credentials
pub async fn list_credentials(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"credentials": []}).to_string()))
}

/// Delete a passkey credential
pub async fn delete_credential(_request: Request) -> laravel::Result<Response> {
    Ok(Response::new(json!({"status": "deleted"}).to_string()))
}
