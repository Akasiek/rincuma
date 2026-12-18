use laravel::http::client::reqwest::Url;
use laravel::http::client::reqwest::header::HeaderValue;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::models::notification_settings::{NotificationProvider, NotificationSettings};

/// The connection reminders go through. Turning reminders on and off is separate, like completing a task.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveConnection {
    #[validate(
        required.message("Choose a supported provider."),
        invalid = "Choose a supported provider."
    )]
    provider: NotificationProvider,
    #[validate(required.message("Enter your ntfy topic URL."))]
    url: String,
    /// Blank keeps the saved secret.
    authorization: Option<String>,
    #[serde(default)]
    remove_authorization: bool,
}

impl SaveConnection {
    /// `None` keeps the saved secret, `Some(None)` clears it and `Some(Some(..))` replaces it.
    fn secret(&self) -> Option<Option<&str>> {
        let entered = self.authorization.as_deref().filter(|value| !value.is_empty());
        let cleared = self.remove_authorization.then_some(None);

        entered.map(Some).or(cleared)
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SaveConnection>,
) -> laravel::Result<Redirect> {
    let url = input.url.trim();
    ensure_topic_url(url)?;
    let secret = input.secret();
    if let Some(Some(value)) = secret {
        ensure_header_value(value)?;
    }

    match NotificationSettings::of(user.id).await? {
        Some(settings) => save(settings, input.provider, url, secret).await?,
        None => {
            create!(NotificationSettings {
                user_id: user.id,
                provider: input.provider,
                url: url,
                authorization: secret.flatten(),
            })
            .await?;
        }
    }
    inertia::flash("toast", "Notification settings saved.")?;

    Ok(Redirect::back())
}

pub async fn enable(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(mut settings) = NotificationSettings::of(user.id).await? else {
        invalid!(enabled => "Save a topic URL first.");
    };
    update!(settings { enabled: true }).await?;
    inertia::flash("toast", "Task reminders turned on.")?;

    Ok(Redirect::back())
}

pub async fn disable(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if let Some(mut settings) = NotificationSettings::of(user.id).await? {
        update!(settings { enabled: false }).await?;
    }
    inertia::flash("toast", "Task reminders turned off.")?;

    Ok(Redirect::back())
}

async fn save(
    mut settings: NotificationSettings,
    provider: NotificationProvider,
    url: &str,
    secret: Option<Option<&str>>,
) -> laravel::Result<()> {
    update!(settings {
        provider: provider,
        url: url
    })
    .await?;
    if let Some(secret) = secret {
        update!(settings { authorization: secret }).await?;
    }

    Ok(())
}

/// A topic URL as legacy accepted it. The URL itself names the private topic, so it carries no
/// credentials or extras.
fn ensure_topic_url(url: &str) -> laravel::Result<()> {
    if url.is_empty() {
        invalid!(url => "Enter your ntfy topic URL.");
    }
    if url.len() > 2048 {
        invalid!(url => "The topic URL must not exceed 2048 bytes.");
    }
    let Ok(parsed) = Url::parse(url) else {
        invalid!(url => "Enter a valid topic URL.");
    };
    let is_web = matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some();
    if !is_web {
        invalid!(url => "Use an HTTP or HTTPS URL.");
    }
    if parsed.path().trim_matches('/').is_empty() {
        invalid!(url => "Include a topic in the URL, for example https://ntfy.example.com/tasks.");
    }
    let has_credentials = !parsed.username().is_empty() || parsed.password().is_some();
    let has_extras = parsed.query().is_some() || parsed.fragment().is_some();
    if has_credentials || has_extras {
        invalid!(url => "Use a URL without credentials, query parameters or fragments.");
    }

    Ok(())
}

/// The secret goes out as a header, so it must be one.
fn ensure_header_value(value: &str) -> laravel::Result<()> {
    if value.len() > 4096 {
        invalid!(authorization => "Authorization must not exceed 4096 bytes.");
    }
    if HeaderValue::from_str(value).is_err() {
        invalid!(authorization => "Authorization must be a single line without control characters.");
    }

    Ok(())
}
