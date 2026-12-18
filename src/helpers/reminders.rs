use std::collections::BTreeMap;

use laravel::notification;
use laravel::time::Timestamp;

use crate::models::notification_settings::NotificationSettings;
use crate::models::task::Task;
use crate::notifications::TasksDue;

/// Sends each user one reminder for their tasks due in the current minute. Like the scheduler,
/// it doesn't make up a minute it missed.
pub async fn send_due_reminders() -> laravel::Result<()> {
    let due = due_tasks_by_user().await?;
    if due.is_empty() {
        return Ok(());
    }

    let user_ids: Vec<u64> = due.keys().copied().collect();
    for settings in NotificationSettings::enabled_for_active(&user_ids).await? {
        let tasks = due.get(&settings.user_id).map(Vec::as_slice).unwrap_or_default();
        remind(&settings, tasks).await;
    }

    Ok(())
}

async fn due_tasks_by_user() -> laravel::Result<BTreeMap<u64, Vec<Task>>> {
    let (start, end) = current_minute()?;
    let tasks = Task::due_at_between(Task::active(Task::query()), start, end)
        .order_by(Task::id)
        .get()
        .await?;
    let mut by_user = BTreeMap::<u64, Vec<Task>>::new();
    for task in tasks {
        by_user.entry(task.user_id).or_default().push(task);
    }

    Ok(by_user)
}

fn current_minute() -> laravel::Result<(Timestamp, Timestamp)> {
    let start = laravel::now().timestamp().as_second().div_euclid(60) * 60;

    Ok((Timestamp::from_second(start)?, Timestamp::from_second(start + 60)?))
}

/// A failed delivery is logged and skipped, so it doesn't hold up other users. No retries.
async fn remind(settings: &NotificationSettings, tasks: &[Task]) {
    let task_ids: Vec<u64> = tasks.iter().map(|task| task.id).collect();
    let names = tasks.iter().map(|task| task.name.clone()).collect();
    match notification::to(settings).send(TasksDue { names }).await {
        Ok(()) => tracing::info!(user.id = settings.user_id, task.ids = ?task_ids, "Reminder delivered"),
        Err(error) => {
            tracing::warn!(user.id = settings.user_id, task.ids = ?task_ids, %error, "Reminder delivery failed");
        }
    }
}
