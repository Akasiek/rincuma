use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::time::tz::TimeZone;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::config::accounts::Accounts;
use crate::helpers::due_window::DueWindow;
use crate::http::time_zone;
use crate::models::User;
use crate::models::navigation_preference::{BuiltInView, NavigationPreference};
use crate::models::project::Project;
use crate::models::tag::Tag;
use crate::models::task::Task;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let sidebar = match &user {
            Some(user) => sidebar(user, &time_zone::of(request)).await?,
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
    /// Active task counts of the built-in views, by view. Completed has none.
    counts: Map<String, Value>,
}

async fn sidebar(user: &User, time_zone: &TimeZone) -> laravel::Result<Value> {
    let preferences = NavigationPreference::of(user.id).await?;
    let projects = Project::listed(user.id, Task::active)
        .filter(Project::archived_at.is_null())
        .get()
        .await?;
    let tags = Tag::listed(user.id, Task::active).get().await?;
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
        counts: counts(user, time_zone).await?,
    }))
}

async fn counts(user: &User, time_zone: &TimeZone) -> laravel::Result<Map<String, Value>> {
    let mut counts = Map::new();
    let inbox = Task::active(Task::in_inbox(user.id)).count().await?;
    counts.insert("inbox".to_owned(), json!(inbox));
    let due_views = [
        BuiltInView::Today,
        BuiltInView::NextSevenDays,
        BuiltInView::NextThirtyDays,
    ];
    for view in due_views {
        let days = view.due_days().expect("the view lists tasks by due date");
        let window = DueWindow::days_from_today(time_zone, days)?;
        let count = Task::active(Task::due_within(Task::owned_by(user.id), &window))
            .count()
            .await?;
        counts.insert(json!(view).as_str().unwrap_or_default().to_owned(), json!(count));
    }

    Ok(counts)
}
