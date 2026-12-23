use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use laravel::time::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// The service reminders go through. Stored by its Serde name, like `ntfy`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationProvider {
    Ntfy,
}

/// Where a user's task reminders go. One row per user.
#[model(table = "notification_settings")]
pub struct NotificationSettings {
    pub id: u64,
    pub user_id: u64,
    pub provider: NotificationProvider,
    #[default]
    pub enabled: bool,
    pub url: String,
    /// A full `Authorization` header value, such as `Bearer …`. Never sent to the frontend.
    #[serde(skip)]
    pub authorization: Option<Encrypted<String>>,
    /// Whether reminders carry the "Open" and "Complete" actions.
    #[default]
    pub actions_enabled: bool,
    /// Works only while `enabled` is on too.
    #[default]
    pub daily_reminder_enabled: bool,
    #[default]
    pub daily_reminder_time: Time,
    /// The IANA zone the time is in, from the browser that last saved the daily reminder.
    pub daily_reminder_time_zone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The settings as the settings page shows them, without the secret.
#[derive(Serialize)]
pub struct SettingsProps {
    pub provider: NotificationProvider,
    pub enabled: bool,
    pub url: String,
    pub has_authorization: bool,
    pub actions_enabled: bool,
    pub daily_reminder: DailyReminderProps,
}

#[derive(Serialize)]
pub struct DailyReminderProps {
    pub enabled: bool,
    /// Like `07:45`.
    pub time: String,
    pub time_zone: Option<String>,
}

impl NotificationSettings {
    pub async fn of(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::user_id.eq(user_id)).first().await
    }

    /// Enabled settings of the active users among `user_ids`.
    pub async fn enabled_for_active(user_ids: &[u64]) -> laravel::Result<Vec<Self>> {
        let active = User::query()
            .filter(User::id.is_in(user_ids) & User::is_active.eq(true))
            .get()
            .await?;
        let active_ids: Vec<u64> = active.iter().map(|user| user.id).collect();

        Self::query()
            .filter(Self::user_id.is_in(&active_ids) & Self::enabled.eq(true))
            .get()
            .await
    }

    /// Settings with both the reminders and the daily one on, of inactive users too.
    pub async fn with_daily_reminder() -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::enabled.eq(true) & Self::daily_reminder_enabled.eq(true))
            .get()
            .await
    }

    /// The user's day whose daily reminder goes out from `start` until `end`, if one does.
    /// A time that a clock change skips moves forward; one that occurs twice counts once.
    pub fn daily_reminder_day(&self, start: Timestamp, end: Timestamp) -> Option<Date> {
        let zone = TimeZone::get(self.daily_reminder_time_zone.as_deref()?).ok()?;
        let day = zone.to_datetime(start).date();
        let reminder = zone.to_timestamp(day.to_datetime(self.daily_reminder_time)).ok()?;

        (start..end).contains(&reminder).then_some(day)
    }

    pub fn props(&self) -> SettingsProps {
        SettingsProps {
            provider: self.provider,
            enabled: self.enabled,
            url: self.url.clone(),
            has_authorization: self.authorization.is_some(),
            actions_enabled: self.actions_enabled,
            daily_reminder: DailyReminderProps {
                enabled: self.daily_reminder_enabled,
                time: self.daily_reminder_time.strftime("%H:%M").to_string(),
                time_zone: self.daily_reminder_time_zone.clone(),
            },
        }
    }
}
