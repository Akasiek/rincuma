use laravel::http::client::{self, reqwest};
use laravel::notification;
use laravel::notification::Receives;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::notification_settings::{NotificationProvider, NotificationSettings};

#[derive(Clone, Copy)]
pub struct Ntfy;

/// The topic one user's messages go to.
#[derive(Serialize, Deserialize)]
pub struct NtfyRoute {
    pub url: String,
    /// A full `Authorization` header value.
    pub authorization: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct NtfyMessage {
    pub title: String,
    pub body: String,
}

#[notification::channel(name = "ntfy")]
impl Ntfy {
    /// A redirect counts as a failure: following it could send the secret elsewhere.
    async fn send(route: NtfyRoute, message: NtfyMessage) -> laravel::Result<()> {
        let mut request = client::post(route.url)
            // The URL path is the private topic name.
            .redact_url()
            .timeout(10.seconds())
            .configure_transport(|transport| {
                transport
                    .redirect(reqwest::redirect::Policy::none())
                    .connect_timeout(std::time::Duration::from_secs(5))
            })
            .header("Title", message.title)
            .body(message.body, "text/plain; charset=utf-8");
        if let Some(authorization) = route.authorization {
            request = request.header("Authorization", authorization);
        }
        request.ensure_successful().await?;

        Ok(())
    }
}

/// Saved ntfy settings are reachable whether reminders are on or not, so a test can go out before
/// they are turned on. The reminder scan picks only enabled settings.
impl Receives<Ntfy> for NotificationSettings {
    fn route(&self) -> Option<NtfyRoute> {
        let is_ntfy = self.provider == NotificationProvider::Ntfy;

        is_ntfy.then(|| NtfyRoute {
            url: self.url.clone(),
            authorization: self.authorization.as_deref().cloned(),
        })
    }
}
