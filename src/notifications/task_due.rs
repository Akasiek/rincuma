use laravel::notification;
use laravel::prelude::*;
use laravel::url;

use crate::http::handlers::{projects, task_completions, views};
use crate::models::notification_settings::NotificationSettings;
use crate::models::task::Task;
use crate::notifications::ntfy::{Ntfy, NtfyMessage, TaskLinks};

/// The reminder of one due task, with buttons that open and complete it.
pub struct TaskDue {
    pub task: Task,
}

#[notification]
impl TaskDue {
    #[via(Ntfy)]
    fn ntfy(&self, _settings: &NotificationSettings) -> laravel::Result<NtfyMessage> {
        let is_date_only = self.task.due_on.is_some();
        let title = if is_date_only {
            "Task is due today"
        } else {
            "Task is due"
        };

        Ok(NtfyMessage {
            title: title.to_owned(),
            body: self.task.name.clone(),
            links: Some(TaskLinks {
                open: open_url(&self.task)?,
                complete: url::temporary_signed_route(task_completions::store, 24.hours(), &self.task)?,
            }),
        })
    }
}

/// The task's form over its project, or over the inbox.
fn open_url(task: &Task) -> laravel::Result<String> {
    match task.project_id {
        Some(project_id) => route!(projects::show, project = project_id, task = task.id),
        None => route!(views::inbox, task = task.id),
    }
}
