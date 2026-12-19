use laravel::inertia;
use laravel::notification;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::models::notification_settings::NotificationSettings;
use crate::notifications::ConnectionTest;

/// Sends a test message through the saved connection, whether reminders are on or not.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(settings) = NotificationSettings::of(user.id).await? else {
        invalid!(test => "Save a topic URL first.");
    };
    if let Err(error) = notification::to(&settings).send(ConnectionTest).await {
        tracing::warn!(user.id = user.id, %error, "Test notification failed");
        invalid!(test => "The test notification failed. Check the topic URL and authorization.");
    }
    inertia::flash("toast", "Test notification sent.")?;

    Ok(Redirect::back())
}
