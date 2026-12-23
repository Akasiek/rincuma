use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::toast;
use crate::models::User;
use crate::models::notification_settings::NotificationSettings;

/// Turns the reminders' "Open" and "Complete" actions on.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(mut settings) = NotificationSettings::of(user.id).await? else {
        invalid!(actions => "Save a topic URL first.");
    };
    update!(settings { actions_enabled: true }).await?;
    toast::flash("Notification actions turned on")?;

    Ok(Redirect::back())
}

/// Turns the actions off. Those already sent work until their link expires.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if let Some(mut settings) = NotificationSettings::of(user.id).await? {
        update!(settings { actions_enabled: false }).await?;
    }
    toast::flash("Notification actions turned off")?;

    Ok(Redirect::back())
}
