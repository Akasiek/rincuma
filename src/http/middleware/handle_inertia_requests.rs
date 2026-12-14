use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::accounts::Accounts;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let email = user.map(|user| user.email);
        let config = laravel::config();

        Ok(props! {
            name => config.app.name.clone(),
            registration_enabled => config.section::<Accounts>().registration_enabled,
            auth => json!({ "user": email.map(|email| json!({ "email": email })) }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
