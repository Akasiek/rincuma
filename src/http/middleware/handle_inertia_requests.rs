use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::accounts::Accounts;
use crate::models::User;
use crate::models::navigation_preference::NavigationPreference;
use crate::models::project::Project;
use crate::models::tag::Tag;
use crate::models::task::Task;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let sidebar = match &user {
            Some(user) => sidebar(user).await?,
            None => Value::Null,
        };
        let config = laravel::config();

        Ok(props! {
            name => config.app.name.clone(),
            registration_enabled => config.section::<Accounts>().registration_enabled,
            auth => json!({ "user": user.map(|user| json!({ "email": user.email })) }),
            sidebar => sidebar,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// What the sidebar shows: the user's navigation preferences, open projects and tags,
/// and active task counts.
#[derive(Serialize)]
struct Sidebar {
    /// Flattened into the settings, which are all missing until the user saves one.
    #[serde(flatten)]
    preferences: Option<NavigationPreference>,
    projects: Vec<Value>,
    tags: Vec<Value>,
    /// Active task counts of the built-in views, by view. #18 adds the other views.
    counts: Value,
}

async fn sidebar(user: &User) -> laravel::Result<Value> {
    let preferences = NavigationPreference::of(user.id).await?;
    let projects = Project::listed(user.id, Task::active)
        .filter(Project::archived_at.is_null())
        .get()
        .await?;
    let tags = Tag::listed(user.id, Task::active).get().await?;
    let inbox = Task::active(Task::in_inbox(user.id)).count().await?;
    let projects = projects
        .iter()
        .map(|project| json!({ "id": project.id, "name": project.name, "color": project.color, "count": project.tasks.count() }))
        .collect();
    let tags = tags
        .iter()
        .map(|tag| json!({ "id": tag.id, "name": tag.name, "color": tag.color, "count": tag.tasks.count() }))
        .collect();

    Ok(json!(Sidebar {
        preferences,
        projects,
        tags,
        counts: json!({ "inbox": inbox }),
    }))
}
