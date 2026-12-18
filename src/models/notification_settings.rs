use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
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

    pub fn props(&self) -> SettingsProps {
        SettingsProps {
            provider: self.provider,
            enabled: self.enabled,
            url: self.url.clone(),
            has_authorization: self.authorization.is_some(),
        }
    }
}
