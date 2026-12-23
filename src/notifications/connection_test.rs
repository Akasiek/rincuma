use laravel::notification;

use crate::models::notification_settings::NotificationSettings;
use crate::notifications::ntfy::{Ntfy, NtfyMessage};

/// A message that shows the saved connection works.
pub struct ConnectionTest;

#[notification]
impl ConnectionTest {
    #[via(Ntfy)]
    fn ntfy(&self, _settings: &NotificationSettings) -> NtfyMessage {
        NtfyMessage {
            title: "Rincuma test".to_owned(),
            body: "Task reminders will arrive here.".to_owned(),
            links: None,
        }
    }
}
