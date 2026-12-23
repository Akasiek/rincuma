use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Time;
use laravel::validation::invalid;

use crate::http::time_zone::{self, ViewerTimeZone};
use crate::http::toast;
use crate::models::User;
use crate::models::notification_settings::NotificationSettings;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveDailyReminder {
    #[validate(
        required.message("Choose a time."),
        invalid = "Enter a time like 12:00."
    )]
    time: Time,
}

/// Turns the Daily reminder on at a time in the viewer's time zone.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    ViewerTimeZone(time_zone): ViewerTimeZone,
    Valid(input): Valid<SaveDailyReminder>,
) -> laravel::Result<Redirect> {
    let Some(mut settings) = NotificationSettings::of(user.id).await? else {
        invalid!(time => "Save a topic URL first.");
    };

    let title = if settings.daily_reminder_enabled {
        "Daily reminder saved"
    } else {
        "Daily reminder turned on"
    };

    update!(settings {
        daily_reminder_enabled: true,
        daily_reminder_time: input.time,
        daily_reminder_time_zone: time_zone::name(&time_zone),
    })
    .await?;
    toast::flash(title)?;

    Ok(Redirect::back())
}

/// Turns the Daily reminder off and keeps its time.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if let Some(mut settings) = NotificationSettings::of(user.id).await? {
        update!(settings {
            daily_reminder_enabled: false
        })
        .await?;
    }
    toast::flash("Daily reminder turned off")?;

    Ok(Redirect::back())
}
