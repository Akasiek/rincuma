use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::tasks::{self, Editor};
use crate::models::User;
use crate::models::task::Task;

/// Active tasks without a project.
pub async fn inbox(Authenticated(user): Authenticated<User>, Query(editor): Query<Editor>) -> laravel::Result<Page> {
    let tasks = Task::cards(Task::in_inbox(user.id)).get().await?;

    Ok(inertia::render(
        "views/Show",
        props! {
            view => "inbox",
            tasks => tasks,
            task => inertia::lazy(async move || tasks::editing(&user, editor.task).await),
        },
    ))
}

pub async fn today() -> Page {
    render("today")
}

pub async fn this_week() -> Page {
    render("next-seven-days")
}

pub async fn next_thirty_days() -> Page {
    render("next-thirty-days")
}

pub async fn completed() -> Page {
    render("completed")
}

/// #18 adds their task lists.
fn render(view: &str) -> Page {
    inertia::render("views/Show", props! { view => view })
}
