use laravel::db;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::recurrence;
use crate::http::time_zone::ViewerTimeZone;
use crate::models::User;
use crate::models::project::Project;
use crate::models::tag::Tag;
use crate::models::task::{Priority, Task, TaskPolicy};
use crate::models::task_series::RecurrenceRule;

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct SaveTask {
    #[validate(required.message("Enter a task name."), max_length(255).message("Task name must not exceed 255 bytes."))]
    name: String,
    description: Option<String>,
    #[serde(default)]
    priority: Priority,
    project_id: Option<u64>,
    due_at: Option<Timestamp>,
    due_on: Option<Date>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(distinct)]
    tag_ids: Vec<u64>,
    /// `null` stops a repeat; a rule starts or changes it.
    #[fill(skip)]
    #[serde(default)]
    recurrence: Option<RecurrenceRule>,
}

impl SaveTask {
    /// Whether saving changes the task's fields or tags.
    async fn changes(&self, task: &Task) -> laravel::Result<bool> {
        let mut stored_tags = recurrence::tag_ids(task).await?;
        let mut saved_tags = self.tag_ids.clone();
        stored_tags.sort_unstable();
        saved_tags.sort_unstable();
        let fields_changed = task.name != self.name
            || task.description != self.description
            || task.priority != self.priority
            || task.project_id != self.project_id
            || task.due_at != self.due_at
            || task.due_on != self.due_on;

        Ok(fields_changed || stored_tags != saved_tags)
    }
}

/// A checklist tick saves only the description, so it can't overwrite fields changed elsewhere.
#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct UpdateDescription {
    description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreTask {
    #[validate(required)]
    deleted_at: Timestamp,
}

/// The task the editor shows, from `?task=ID` on a task list.
#[laravel::query]
pub struct Editor {
    pub task: Option<u64>,
}

/// The task for the editor of a task list page, if the page asked for one.
pub async fn editing(user: &User, id: Option<u64>) -> laravel::Result<Option<Task>> {
    let Some(id) = id else {
        return Ok(None);
    };
    let mut task = Task::find_or_fail(id).await?;
    // Deleting from the editor redirects back to its address; the modal then closes.
    let deleted_by_user = task.user_id == user.id && task.deleted_at.is_some();
    if deleted_by_user {
        return Ok(None);
    }
    user.authorize(TaskPolicy::manage, &task).await?;
    task.load((Task::project, Task::tags, Task::series)).await?;

    Ok(Some(task))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    ViewerTimeZone(time_zone): ViewerTimeZone,
    Valid(input): Valid<SaveTask>,
) -> laravel::Result<Redirect> {
    ensure_single_due_date(&input)?;
    ensure_project_open(&user, input.project_id).await?;
    ensure_tags_owned(&user, &input.tag_ids).await?;
    db::transaction(async |_| {
        let mut task = create!(Task {
            user_id: user.id,
            ..&input
        })
        .await?;
        task.tags().sync(&input.tag_ids).await?;
        recurrence::apply_rule(&mut task, None, input.recurrence.as_ref(), &time_zone).await
    })
    .await?;
    inertia::flash("toast", format!("Task “{}” created.", input.name))?;

    Ok(Redirect::back())
}

/// Replaces every field. A project archived after it was set may stay.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    task: Task,
    ViewerTimeZone(time_zone): ViewerTimeZone,
    Valid(input): Valid<SaveTask>,
) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;
    ensure_single_due_date(&input)?;
    if input.project_id != task.project_id {
        ensure_project_open(&user, input.project_id).await?;
    }
    ensure_tags_owned(&user, &input.tag_ids).await?;
    db::transaction(async |_| {
        let (series, mut task) = recurrence::lock(&task, "recurrence").await?;
        let changed = input.changes(&task).await?;

        update!(task { ..&input }).await?;

        recurrence::mark_edited(&mut task, changed).await?;
        task.tags().sync(&input.tag_ids).await?;
        recurrence::apply_rule(&mut task, series, input.recurrence.as_ref(), &time_zone).await
    })
    .await?;
    inertia::flash("toast", format!("Task “{}” updated.", task.name))?;

    Ok(Redirect::back())
}

pub async fn update_description(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
    Valid(input): Valid<UpdateDescription>,
) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;
    let changed = task.description != input.description;

    update!(task { ..&input }).await?;

    recurrence::mark_edited(&mut task, changed).await?;

    Ok(Redirect::back())
}

/// Completing the active occurrence of a series creates the next one.
pub async fn complete(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    recurrence::complete_task(&task).await?;
    inertia::flash("task_completed", json!({ "id": task.id, "name": task.name }))?;

    Ok(Redirect::back())
}

/// Reopening an occurrence removes the untouched next one its completion created.
pub async fn reopen(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    recurrence::reopen_task(&task).await?;
    inertia::flash("toast", format!("Task “{}” reopened.", task.name))?;

    Ok(Redirect::back())
}

/// Hides the task; deleting the active occurrence stops its series. The flash carries what the
/// toast's Undo sends back to `restore`.
pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;
    // The database keeps whole microseconds, so Undo must get the same time back, not `now()`'s nanoseconds.
    let deleted_at = Timestamp::from_microsecond(laravel::now().timestamp().as_microsecond())?;

    recurrence::delete_task(&task, deleted_at).await?;

    let deletion = json!({ "id": task.id, "name": task.name, "deleted_at": deleted_at });
    inertia::flash("task_deleted", deletion)?;

    Ok(Redirect::back())
}

pub async fn restore(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<RestoreTask>,
) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::restore, &task).await?;
    recurrence::restore_task(&task, |task| ensure_restorable(task, input.deleted_at)).await?;
    inertia::flash("toast", format!("Task “{}” restored.", task.name))?;

    Ok(Redirect::back())
}

fn ensure_single_due_date(input: &SaveTask) -> laravel::Result<()> {
    if input.due_at.is_some() && input.due_on.is_some() {
        invalid!(due_at => "Choose a due date with or without a time, not both.");
    }

    Ok(())
}

async fn ensure_project_open(user: &User, project_id: Option<u64>) -> laravel::Result<()> {
    let Some(id) = project_id else {
        return Ok(());
    };
    if !Project::is_open(user.id, id).await? {
        invalid!(project_id => "Choose one of your projects that isn't archived.");
    }

    Ok(())
}

/// `tag_ids` are distinct, so every one is the user's when the counts match.
async fn ensure_tags_owned(user: &User, tag_ids: &[u64]) -> laravel::Result<()> {
    let owned = Tag::owned_by(user.id).filter(Tag::id.is_in(tag_ids)).count().await?;
    if owned != tag_ids.len() as u64 {
        invalid!(tag_ids => "Choose only your own tags.");
    }

    Ok(())
}

/// Undo works only for the deletion the toast showed, and for 10 minutes.
fn ensure_restorable(task: &Task, deleted_at: Timestamp) -> laravel::Result<()> {
    if task.deleted_at != Some(deleted_at) {
        invalid!(deleted_at => "This task's deletion has changed.");
    }
    if deleted_at.plus(10.minutes()).is_past() {
        invalid!(deleted_at => "The deletion can no longer be undone.");
    }

    Ok(())
}
