use std::collections::BTreeMap;

use laravel::notification;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::notification_settings::NotificationSettings;
use crate::models::task::Task;
use crate::notifications::{TasksDue, TasksDueToday};

/// Sends the reminders of the current minute: one per user for their tasks due in it, and the
/// Daily reminders set to it. Like the scheduler, it doesn't make up a minute it missed.
pub async fn send_due_reminders() -> laravel::Result<()> {
    let (start, end) = current_minute()?;

    send_task_reminders(start, end).await?;
    send_daily_reminders(start, end).await
}

fn current_minute() -> laravel::Result<(Timestamp, Timestamp)> {
    let start = laravel::now().timestamp().as_second().div_euclid(60) * 60;

    Ok((Timestamp::from_second(start)?, Timestamp::from_second(start + 60)?))
}

async fn send_task_reminders(start: Timestamp, end: Timestamp) -> laravel::Result<()> {
    let due = due_tasks_by_user(start, end).await?;
    if due.is_empty() {
        return Ok(());
    }

    let user_ids: Vec<u64> = due.keys().copied().collect();
    for settings in NotificationSettings::enabled_for_active(&user_ids).await? {
        let tasks = due.get(&settings.user_id).map(Vec::as_slice).unwrap_or_default();
        let names = names(tasks);
        let delivery = notification::to(&settings).send(TasksDue { names }).await;

        log_delivery(&settings, tasks, delivery);
    }

    Ok(())
}

async fn due_tasks_by_user(start: Timestamp, end: Timestamp) -> laravel::Result<BTreeMap<u64, Vec<Task>>> {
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

async fn send_daily_reminders(start: Timestamp, end: Timestamp) -> laravel::Result<()> {
    let days: BTreeMap<u64, Date> = NotificationSettings::with_daily_reminder()
        .await?
        .iter()
        .filter_map(|settings| Some((settings.user_id, settings.daily_reminder_day(start, end)?)))
        .collect();
    if days.is_empty() {
        return Ok(());
    }

    let user_ids: Vec<u64> = days.keys().copied().collect();
    for settings in NotificationSettings::enabled_for_active(&user_ids).await? {
        let tasks = tasks_due_on(settings.user_id, days[&settings.user_id]).await?;
        if tasks.is_empty() {
            continue;
        }

        let names = names(&tasks);
        let delivery = notification::to(&settings).send(TasksDueToday { names }).await;
        log_delivery(&settings, &tasks, delivery);
    }

    Ok(())
}

async fn tasks_due_on(user_id: u64, day: Date) -> laravel::Result<Vec<Task>> {
    Task::due_on_day(Task::active(Task::query()), day)
        .filter(Task::user_id.eq(user_id))
        .order_by(Task::id)
        .get()
        .await
}

fn names(tasks: &[Task]) -> Vec<String> {
    tasks.iter().map(|task| task.name.clone()).collect()
}

/// A failed delivery is logged and skipped, so it doesn't hold up other users. No retries.
fn log_delivery(settings: &NotificationSettings, tasks: &[Task], delivery: laravel::Result<()>) {
    let task_ids: Vec<u64> = tasks.iter().map(|task| task.id).collect();
    match delivery {
        Ok(()) => tracing::info!(user.id = settings.user_id, task.ids = ?task_ids, "Reminder delivered"),
        Err(error) => {
            tracing::warn!(user.id = settings.user_id, task.ids = ?task_ids, %error, "Reminder delivery failed");
        }
    }
}
