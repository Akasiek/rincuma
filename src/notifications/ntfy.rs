use laravel::http::client::{self, reqwest};
use laravel::notification;
use laravel::notification::Receives;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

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
    pub links: Option<TaskLinks>,
}

/// Where a task's message leads.
#[derive(Serialize, Deserialize)]
pub struct TaskLinks {
    /// Opened by a tap on the message, and by its "Open" button.
    pub open: String,
    /// Completes the task without a login, so it must stay out of logs. Without it there are no actions.
    pub complete: Option<String>,
}

impl TaskLinks {
    /// The actions as ntfy's JSON. "Complete" dismisses the message once the request succeeds.
    fn actions(&self) -> Option<String> {
        let complete = self.complete.as_ref()?;
        let actions = json!([
            { "action": "view", "label": "Open", "url": self.open },
            { "action": "http", "label": "Complete", "url": complete, "method": "POST", "clear": true },
        ]);

        Some(actions.to_string())
    }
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
        if let Some(links) = message.links {
            if let Some(actions) = links.actions() {
                request = request.header("Actions", actions);
            }
            request = request.header("Click", links.open);
        }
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
