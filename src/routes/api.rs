use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::task_completions;

/// Called by ntfy, on a phone or from its web app: no session, no CSRF token, any origin.
pub fn routes(route: &mut Router) {
    route
        .post("/tasks/{task}/completion", task_completions::store)
        .middleware(ValidateSignature);
}
