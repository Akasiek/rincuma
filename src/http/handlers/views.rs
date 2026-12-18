use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::helpers::due_window::DueWindow;
use crate::helpers::task_group::{TaskGroup, TaskGroups};
use crate::http::handlers::tasks::{self, Editor};
use crate::http::time_zone;
use crate::models::User;
use crate::models::navigation_preference::BuiltInView;
use crate::models::task::Task;

/// Active tasks without a project.
pub async fn inbox(
    Authenticated(user): Authenticated<User>,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    let tasks = Task::active(Task::in_inbox(user.id));
    let tasks = Task::cards(Task::newest_first(tasks)).get().await?;
    let groups = TaskGroups::new(time_zone::of(&request)).by_due(tasks);

    Ok(render(BuiltInView::Inbox, groups, user, editor))
}

pub async fn today(
    Authenticated(user): Authenticated<User>,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    due_view(BuiltInView::Today, user, editor, request).await
}

pub async fn this_week(
    Authenticated(user): Authenticated<User>,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    due_view(BuiltInView::NextSevenDays, user, editor, request).await
}

pub async fn next_thirty_days(
    Authenticated(user): Authenticated<User>,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    due_view(BuiltInView::NextThirtyDays, user, editor, request).await
}

/// Completed tasks, latest first.
pub async fn completed(
    Authenticated(user): Authenticated<User>,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    let tasks = Task::completed(Task::owned_by(user.id))
        .order_by(Task::completed_at.desc())
        .order_by(Task::id.desc());
    // shortcut: loads every completed task; paginate once the list grows long.
    let tasks = Task::cards(tasks).get().await?;
    let groups = TaskGroups::new(time_zone::of(&request)).by_completion(tasks);

    Ok(render(BuiltInView::Completed, groups, user, editor))
}

/// Tasks due in the view's days, soonest first, with active overdue tasks.
async fn due_view(view: BuiltInView, user: User, editor: Editor, request: Request) -> laravel::Result<Page> {
    let time_zone = time_zone::of(&request);
    let days = view.due_days().expect("the view lists tasks by due date");
    let window = DueWindow::days_from_today(&time_zone, days)?;
    let tasks = Task::due_within(Task::owned_by(user.id), &window);
    let tasks = Task::soonest_due_first(tasks, time_zone::name(&time_zone));
    let tasks = Task::cards(tasks).get().await?;
    let groups = TaskGroups::new(time_zone).by_due(tasks);

    Ok(render(view, groups, user, editor))
}

fn render(view: BuiltInView, groups: Vec<TaskGroup>, user: User, editor: Editor) -> Page {
    inertia::render(
        "views/Show",
        props! {
            view => view,
            groups => groups,
            task => inertia::lazy(async move || tasks::editing(&user, editor.task).await),
        },
    )
}
