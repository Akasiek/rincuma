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
        let count = self.names.len();
        let title = if count == 1 {
            "Task is due".to_owned()
        } else {
            format!("{count} tasks are due")
        };

        NtfyMessage {
            title,
            body: self.names.join("\n"),
        }
    }
}
