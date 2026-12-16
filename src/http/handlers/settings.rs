use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::models::project::Project;
use crate::models::tag::Tag;

pub async fn navigation() -> Page {
    inertia::render("settings/Show", props! { tab => "navigation" })
}

/// Archived projects included, since this is where they are unarchived.
pub async fn projects(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name)
        .get()
        .await?;

    Ok(inertia::render(
        "settings/Show",
        props! { tab => "projects", projects => projects },
    ))
}

pub async fn tags(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tags = Tag::query()
        .filter(Tag::user_id.eq(user.id))
        .order_by(Tag::name)
        .get()
        .await?;

    Ok(inertia::render("settings/Show", props! { tab => "tags", tags => tags }))
}
