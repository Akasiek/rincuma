use laravel::http::NoContent;
use laravel::prelude::*;

use crate::http::recurrence;
use crate::models::User;
use crate::models::task::{Task, TaskPolicy};

/// Completes the task from a reminder's button. The signed URL stands in for the owner's login.
pub async fn store(task: Task) -> laravel::Result<NoContent> {
    let owner = User::find(task.user_id).await?.or_abort(404)?;
    laravel::abort_unless(owner.is_active, 404)?;
    owner.authorize(TaskPolicy::manage, &task).await?;

    recurrence::complete_task(&task).await?;

    Ok(NoContent)
}
