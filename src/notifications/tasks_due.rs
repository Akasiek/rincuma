use laravel::notification;

use crate::models::notification_settings::NotificationSettings;
use crate::notifications::ntfy::{Ntfy, NtfyMessage};

/// One reminder for the tasks a user has due in the same minute.
pub struct TasksDue {
    pub names: Vec<String>,
}

#[notification]
impl TasksDue {
    #[via(Ntfy)]
    fn ntfy(&self, _settings: &NotificationSettings) -> NtfyMessage {
        message(&self.names, "due")
    }
}

/// The Daily reminder: a user's tasks due today without a time.
pub struct TasksDueToday {
    pub names: Vec<String>,
}

#[notification]
impl TasksDueToday {
    #[via(Ntfy)]
    fn ntfy(&self, _settings: &NotificationSettings) -> NtfyMessage {
        message(&self.names, "due today")
    }
}

fn message(names: &[String], due: &str) -> NtfyMessage {
    let count = names.len();
    let title = if count == 1 {
        format!("Task is {due}")
    } else {
        format!("{count} tasks are {due}")
    };

    NtfyMessage {
        title,
        body: names.join("\n"),
    }
}
