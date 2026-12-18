use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::models::notification_settings::NotificationSettings;
use crate::models::project::Project;
use crate::models::tag::Tag;
use crate::models::task::Task;

pub async fn navigation() -> Page {
    inertia::render("settings/Show", props! { tab => "navigation" })
}

/// Archived projects included, since this is where they are unarchived.
/// Each counts its tasks that aren't deleted, completed ones included.
pub async fn projects(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::listed(user.id, Task::not_deleted).get().await?;

    Ok(inertia::render(
        "settings/Show",
        props! { tab => "projects", projects => projects },
    ))
}

pub async fn tags(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tags = Tag::listed(user.id, Task::not_deleted).get().await?;

    Ok(inertia::render("settings/Show", props! { tab => "tags", tags => tags }))
}

/// The secret stays on the server; the page only learns whether one is saved.
pub async fn notifications(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = NotificationSettings::of(user.id).await?;
    let notifications = settings.as_ref().map(NotificationSettings::props);

    Ok(inertia::render(
        "settings/Show",
        props! { tab => "notifications", notifications => notifications },
    ))
}
