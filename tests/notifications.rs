use app::helpers::reminders::send_due_reminders;
use app::models::User;
use app::models::notification_settings::{NotificationProvider, NotificationSettings};
use app::models::task::Task;
use app::notifications::TaskDue;
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

const TOPIC: &str = "https://ntfy.example.com/my-tasks";
const ACTIONS: &str = "/settings/notifications/actions";
const SECRET: &str = "Bearer tk_secret";
/// Halfway through the 07:00 minute.
const NOW: &str = "2026-12-18T07:00:30Z";

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

async fn save_connection(app: &Application, user: &User, form: serde_json::Value) -> TestResponse {
    app.put("/settings/notifications")
        .acting_as(user)
        .from("/settings/notifications")
        .json(form)
        .await
}

async fn settings_of(user: &User) -> laravel::Result<NotificationSettings> {
    Ok(NotificationSettings::of(user.id)
        .await?
        .expect("the user has notification settings"))
}

/// Enabled ntfy settings with a secret.
async fn reminders_on(user: &User, url: &str) -> laravel::Result<NotificationSettings> {
    create!(NotificationSettings {
        user_id: user.id,
        provider: NotificationProvider::Ntfy,
        enabled: true,
        url: url,
        authorization: Some(SECRET),
    })
    .await
}

async fn due(user: &User, name: &str, due_at: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name,
        due_at: at(due_at)
    })
    .await
}

#[laravel::test]
async fn users_save_a_connection_with_a_secret_the_page_never_shows(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    save_connection(
        &app,
        &user,
        json!({ "provider": "ntfy", "url": format!(" {TOPIC} "), "authorization": SECRET }),
    )
    .await
    .assert_redirect_back_without_errors();

    let settings = settings_of(&user).await?;
    assert_eq!(settings.provider, NotificationProvider::Ntfy);
    assert_eq!(settings.url, TOPIC);
    assert!(!settings.enabled);
    assert_eq!(settings.authorization.as_deref().map(String::as_str), Some(SECRET));
    app.assert_database_missing("notification_settings", json!({ "authorization": SECRET }))
        .await;
    app.get("/settings/notifications")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tab", "notifications")
        .equals("notifications.url", TOPIC)
        .equals("notifications.has_authorization", true)
        .equals("notifications.actions_enabled", true)
        .missing("notifications.authorization");

    Ok(())
}

#[laravel::test]
async fn a_blank_secret_keeps_the_saved_one_and_removing_clears_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    reminders_on(&user, TOPIC).await?;
    let other_topic = "https://ntfy.example.com/other";

    save_connection(
        &app,
        &user,
        json!({ "provider": "ntfy", "url": other_topic, "authorization": "" }),
    )
    .await
    .assert_redirect_back_without_errors();
    let kept = settings_of(&user).await?;
    assert_eq!(kept.url, other_topic);
    assert_eq!(kept.authorization.as_deref().map(String::as_str), Some(SECRET));

    save_connection(
        &app,
        &user,
        json!({ "provider": "ntfy", "url": other_topic, "remove_authorization": true }),
    )
    .await
    .assert_redirect_back_without_errors();
    assert!(settings_of(&user).await?.authorization.is_none());

    Ok(())
}

#[laravel::test]
async fn settings_belong_to_one_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    reminders_on(&other, TOPIC).await?;

    save_connection(
        &app,
        &user,
        json!({ "provider": "ntfy", "url": "https://ntfy.example.com/mine" }),
    )
    .await
    .assert_redirect_back_without_errors();

    assert_eq!(settings_of(&other).await?.url, TOPIC);
    app.get("/settings/notifications")
        .acting_as(&User::factory().create().await?)
        .await
        .assert_inertia()
        .equals("notifications", json!(null));

    Ok(())
}

#[laravel::test]
async fn invalid_connections_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long_secret = "x".repeat(4097);
    // (provider, url, authorization, the field that fails, its message)
    let invalid = [
        ("ntfy", "", "", "url", "Enter your ntfy topic URL."),
        ("ntfy", "not a url", "", "url", "Enter a valid topic URL."),
        (
            "ntfy",
            "ftp://ntfy.example.com/tasks",
            "",
            "url",
            "Use an HTTP or HTTPS URL.",
        ),
        (
            "ntfy",
            "https://ntfy.example.com/",
            "",
            "url",
            "Include a topic in the URL",
        ),
        (
            "ntfy",
            "https://user:pass@ntfy.example.com/tasks",
            "",
            "url",
            "without credentials",
        ),
        (
            "ntfy",
            "https://ntfy.example.com/tasks?x=1",
            "",
            "url",
            "without credentials",
        ),
        ("ntfy", TOPIC, "Bearer x\r\nX-Evil: 1", "authorization", "a single line"),
        (
            "ntfy",
            TOPIC,
            &long_secret,
            "authorization",
            "must not exceed 4096 bytes",
        ),
        ("pushover", TOPIC, "", "provider", "Choose a supported provider."),
        ("", TOPIC, "", "provider", "Choose a supported provider."),
    ];

    for (provider, url, authorization, field, message) in invalid {
        save_connection(
            &app,
            &user,
            json!({ "provider": provider, "url": url, "authorization": authorization }),
        )
        .await
        .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_empty("notification_settings").await;

    Ok(())
}

#[laravel::test]
async fn reminders_turn_on_only_after_a_topic_is_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let switch = "/settings/notifications/enabled";

    app.post(switch)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_with_errors(&["enabled"]);

    save_connection(&app, &user, json!({ "provider": "ntfy", "url": TOPIC }))
        .await
        .assert_redirect_back_without_errors();
    app.post(switch)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_without_errors();
    assert!(settings_of(&user).await?.enabled);

    app.delete(switch)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_without_errors();
    assert!(!settings_of(&user).await?.enabled);

    Ok(())
}

async fn send_test(app: &Application, user: &User) -> TestResponse {
    app.post("/settings/notifications/test")
        .acting_as(user)
        .from("/settings/notifications")
        .await
}

#[laravel::test]
async fn a_test_goes_to_the_saved_topic_while_reminders_are_off(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;
    create!(NotificationSettings {
        user_id: user.id,
        provider: NotificationProvider::Ntfy,
        url: TOPIC,
        authorization: Some(SECRET),
    })
    .await?;

    app.post("/settings/notifications/test")
        .acting_as(&user)
        .from("/settings/notifications")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast.title", "Test notification sent");

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        request.url() == TOPIC
            && request.has_header("title", "Rincuma test")
            && request.has_header("authorization", SECRET)
            && request.header("actions").is_none()
            && request.body() == b"Task reminders will arrive here."
    });

    Ok(())
}

#[laravel::test]
async fn a_test_needs_a_saved_topic(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;

    send_test(&app, &user)
        .await
        .assert_invalid_messages(&[("test", "Save a topic URL first.")]);

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_failed_test_says_so(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("ntfy.example.com/*", 401);
    let user = User::factory().create().await?;
    reminders_on(&user, TOPIC).await?;

    send_test(&app, &user)
        .await
        .assert_invalid_messages(&[("test", "The test notification failed.")]);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_notification_settings(app: Application) {
    app.get("/settings/notifications").await.assert_redirect_to("/login");
    app.put("/settings/notifications")
        .form([("provider", "ntfy"), ("url", TOPIC)])
        .await
        .assert_redirect_to("/login");
    app.post("/settings/notifications/enabled")
        .await
        .assert_redirect_to("/login");
    app.delete("/settings/notifications/enabled")
        .await
        .assert_redirect_to("/login");
    app.post("/settings/notifications/test")
        .await
        .assert_redirect_to("/login");
    app.post(ACTIONS).await.assert_redirect_to("/login");
    app.delete(ACTIONS).await.assert_redirect_to("/login");
    app.assert_database_empty("notification_settings").await;
}

#[laravel::test]
async fn tasks_due_in_the_same_minute_send_a_reminder_each(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let http = client::fake();
    let user = User::factory().create().await?;
    reminders_on(&user, TOPIC).await?;
    due(&user, "Water the plants 🌱", "2026-12-18T07:00:00Z").await?;
    due(&user, "Café order", "2026-12-18T07:00:59Z").await?;

    send_due_reminders().await?;

    http.assert_sent_count(2);
    for name in ["Water the plants 🌱", "Café order"] {
        http.assert_sent(|request| {
            request.url() == TOPIC
                && request.has_header("title", "Task is due")
                && request.has_header("authorization", SECRET)
                && request.has_header("content-type", "text/plain; charset=utf-8")
                && request.body() == name.as_bytes()
        });
    }

    Ok(())
}

#[laravel::test]
async fn one_due_task_sends_its_name(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let http = client::fake();
    let user = User::factory().create().await?;
    create!(NotificationSettings {
        user_id: user.id,
        provider: NotificationProvider::Ntfy,
        enabled: true,
        url: TOPIC,
    })
    .await?;
    due(&user, "Water", "2026-12-18T07:00:10Z").await?;

    send_due_reminders().await?;

    http.assert_sent(|request| {
        request.has_header("title", "Task is due")
            && request.header("authorization").is_none()
            && request.body() == b"Water"
    });

    Ok(())
}

#[laravel::test]
async fn only_open_tasks_due_this_minute_send_reminders(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let http = client::fake();
    let user = User::factory().create().await?;
    reminders_on(&user, TOPIC).await?;
    due(&user, "Earlier", "2026-12-18T06:59:59Z").await?;
    due(&user, "Later", "2026-12-18T07:01:00Z").await?;
    create!(Task {
        user_id: user.id,
        name: "Done",
        due_at: at("2026-12-18T07:00:00Z"),
        completed_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Gone",
        due_at: at("2026-12-18T07:00:00Z"),
        deleted_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "All day",
        due_on: "2026-12-18".parse::<Date>()?
    })
    .await?;

    send_due_reminders().await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn disabled_settings_and_inactive_users_get_no_reminders(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let http = client::fake();
    let disabled = User::factory().create().await?;
    create!(NotificationSettings {
        user_id: disabled.id,
        provider: NotificationProvider::Ntfy,
        url: TOPIC,
    })
    .await?;
    let inactive = User::factory().inactive().create().await?;
    reminders_on(&inactive, TOPIC).await?;
    for user in [&disabled, &inactive] {
        due(user, "Water", "2026-12-18T07:00:00Z").await?;
    }

    send_due_reminders().await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn redirects_and_client_errors_are_failed_deliveries(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let settings = reminders_on(&user, TOPIC).await?;
    let task = due(&user, "Water", "2026-12-18T07:00:00Z").await?;

    for status in [302, 404] {
        let _http = client::fake().with("ntfy.example.com/*", status);
        let task = task.clone();

        let sent = notification::to(&settings).send(TaskDue { task }).await;

        assert!(sent.is_err(), "a {status} response must fail");
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_delivery_skips_the_rest_of_that_users_reminders_only(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let failing_topic = "https://ntfy.example.com/failing";
    let http = client::fake().with("ntfy.example.com/failing", 500);
    let failing = User::factory().create().await?;
    let working = User::factory().create().await?;
    reminders_on(&failing, failing_topic).await?;
    reminders_on(&working, TOPIC).await?;
    due(&failing, "Water", "2026-12-18T07:00:00Z").await?;
    due(&failing, "Skipped", "2026-12-18T07:00:00Z").await?;
    due(&working, "Feed the cat", "2026-12-18T07:00:00Z").await?;

    send_due_reminders().await?;

    http.assert_sent_count(2);
    http.assert_sent(|request| request.url() == failing_topic && request.body() == b"Water");
    http.assert_sent(|request| request.url() == TOPIC && request.body() == b"Feed the cat");

    Ok(())
}

#[laravel::test]
async fn actions_need_a_saved_topic(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(ACTIONS)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_with_errors(&["actions"]);

    Ok(())
}

#[laravel::test]
async fn users_turn_their_own_actions_off_and_on(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let other_topic = "https://ntfy.example.com/other";
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    reminders_on(&user, TOPIC).await?;
    reminders_on(&other, other_topic).await?;
    due(&user, "Water", "2026-12-18T07:00:00Z").await?;
    due(&other, "Feed the cat", "2026-12-18T07:00:00Z").await?;

    app.delete(ACTIONS)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_without_errors();
    let http = client::fake();
    send_due_reminders().await?;
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url() == TOPIC && request.header("actions").is_none() && request.header("click").is_some()
    });
    http.assert_sent(|request| request.url() == other_topic && request.header("actions").is_some());

    app.post(ACTIONS)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_without_errors();
    let http = client::fake();
    send_due_reminders().await?;
    http.assert_sent(|request| request.url() == TOPIC && request.header("actions").is_some());

    Ok(())
}
