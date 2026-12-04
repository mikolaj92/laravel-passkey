use laravel::http::{Request, Response};
use laravel::routing::Router;
use crate::handlers;

pub fn web(route: &mut Router) {
    // Passkey registration endpoints
    route.post("/passkey/register/start", handlers::start_registration);
    route.post("/passkey/register/finish", handlers::finish_registration);
    
    // Passkey authentication endpoints
    route.post("/passkey/authenticate/start", handlers::start_authentication);
    route.post("/passkey/authenticate/finish", handlers::finish_authentication);
    
    // Passkey management endpoints
    route.get("/passkey/credentials", handlers::list_credentials);
    route.delete("/passkey/credentials/{id}", handlers::delete_credential);
}
