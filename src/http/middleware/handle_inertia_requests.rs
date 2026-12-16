use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::accounts::Accounts;
use crate::models::User;
use crate::models::navigation_preference::NavigationPreference;
use crate::models::project::Project;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let navigation = match &user {
            Some(user) => navigation(user).await?,
            None => Value::Null,
        };
        let config = laravel::config();

        Ok(props! {
            name => config.app.name.clone(),
            registration_enabled => config.section::<Accounts>().registration_enabled,
            auth => json!({ "user": user.map(|user| json!({ "email": user.email })) }),
            navigation => navigation,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// What the sidebar shows: the user's navigation preferences and projects.
#[derive(Serialize)]
struct Navigation {
    /// Flattened into the settings, which are all missing until the user saves one.
    #[serde(flatten)]
    preferences: Option<NavigationPreference>,
    projects: Vec<Value>,
}

async fn navigation(user: &User) -> laravel::Result<Value> {
    let preferences = NavigationPreference::of(user.id).await?;
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name)
        .get()
        .await?;
    let projects: Vec<Value> = projects
        .iter()
        .map(|project| json!({ "id": project.id, "name": project.name }))
        .collect();

    Ok(json!(Navigation { preferences, projects }))
}
