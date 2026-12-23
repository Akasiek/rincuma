use app::helpers::reminders::send_due_reminders;
use app::models::User;
use app::models::notification_settings::{NotificationProvider, NotificationSettings};
use app::models::task::Task;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};

const TOPIC: &str = "https://ntfy.example.com/my-tasks";
const SETTING: &str = "/settings/notifications/daily-reminder";
const WARSAW: &str = "Europe/Warsaw";
/// Noon in Warsaw.
const NOON: &str = "2026-12-18T11:00:30Z";
const TODAY: &str = "2026-12-18";

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

fn time(time: &str) -> Time {
    time.parse().expect("a valid time")
}

/// Task reminders on, without a daily one.
async fn connection(user: &User) -> laravel::Result<NotificationSettings> {
    create!(NotificationSettings {
        user_id: user.id,
        provider: NotificationProvider::Ntfy,
        enabled: true,
        url: TOPIC,
    })
    .await
}

async fn daily_reminder(user: &User, at: &str, time_zone: &str) -> laravel::Result<NotificationSettings> {
    let mut settings = connection(user).await?;
    update!(settings {
        daily_reminder_enabled: true,
        daily_reminder_time: time(at),
        daily_reminder_time_zone: time_zone,
    })
    .await?;

    Ok(settings)
}

async fn due_on(user: &User, name: &str, day: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name,
        due_on: day.parse::<Date>()?
    })
    .await
}

async fn save(app: &Application, user: &User, time: &str, time_zone: &'static str) -> TestResponse {
    app.put(SETTING)
        .acting_as(user)
        .from("/settings/notifications")
        .cookie("time_zone", time_zone)
        .form([("time", time)])
        .await
}

async fn settings_of(user: &User) -> laravel::Result<NotificationSettings> {
    Ok(NotificationSettings::of(user.id)
        .await?
        .expect("the user has notification settings"))
}

#[laravel::test]
async fn it_is_off_at_noon_until_saved_with_the_viewers_time_zone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    connection(&user).await?;

    app.get("/settings/notifications")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(
            "notifications.daily_reminder",
            json!({ "enabled": false, "time": "12:00", "time_zone": null }),
        );

    save(&app, &user, "07:45", WARSAW)
        .await
        .assert_redirect_back_without_errors();
    let settings = settings_of(&user).await?;
    assert!(settings.daily_reminder_enabled);
    assert_eq!(settings.daily_reminder_time, time("07:45"));
    assert_eq!(settings.daily_reminder_time_zone.as_deref(), Some(WARSAW));

    save(&app, &user, "08:00", "Europe/London")
        .await
        .assert_redirect_back_without_errors();
    let settings = settings_of(&user).await?;
    assert_eq!(settings.daily_reminder_time_zone.as_deref(), Some("Europe/London"));

    app.delete(SETTING)
        .acting_as(&user)
        .from("/settings/notifications")
        .await
        .assert_redirect_back_without_errors();
    let settings = settings_of(&user).await?;
    assert!(!settings.daily_reminder_enabled);
    assert_eq!(settings.daily_reminder_time, time("08:00"));

    Ok(())
}

#[laravel::test]
async fn it_needs_a_saved_topic_and_a_real_time(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    save(&app, &user, "12:00", WARSAW)
        .await
        .assert_redirect_back_with_errors(&["time"]);

    connection(&user).await?;
    for invalid in ["", "25:00", "noon"] {
        save(&app, &user, invalid, WARSAW)
            .await
            .assert_redirect_back_with_errors(&["time"]);
    }
    assert!(!settings_of(&user).await?.daily_reminder_enabled);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_it(app: Application) {
    app.put(SETTING)
        .form([("time", "12:00")])
        .await
        .assert_redirect_to("/login");
    app.delete(SETTING).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn each_open_task_due_today_without_a_time_sends_its_own_notification(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOON));
    let http = client::fake();
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    daily_reminder(&user, "12:00", WARSAW).await?;
    due_on(&user, "Water the plants 🌱", TODAY).await?;
    due_on(&user, "Café order", TODAY).await?;
    due_on(&user, "Overdue", "2026-12-17").await?;
    due_on(&user, "Tomorrow", "2026-12-19").await?;
    due_on(&other, "Not yours", TODAY).await?;
    let mut done = due_on(&user, "Done", TODAY).await?;
    update!(done {
        completed_at: laravel::now()
    })
    .await?;
    let mut deleted = due_on(&user, "Gone", TODAY).await?;
    update!(deleted {
        deleted_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "This evening",
        due_at: at("2026-12-18T18:00:00Z")
    })
    .await?;

    send_due_reminders().await?;

    http.assert_sent_count(2);
    for name in ["Water the plants 🌱", "Café order"] {
        http.assert_sent(|request| {
            request.url() == TOPIC
                && request.has_header("title", "Task is due today")
                && request.header("actions").is_some()
                && request.body() == name.as_bytes()
        });
    }

    Ok(())
}

#[laravel::test]
async fn it_goes_out_only_in_its_minute_and_with_tasks_due(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;
    daily_reminder(&user, "12:00", WARSAW).await?;

    app.travel_to(at(NOON));
    send_due_reminders().await?;
    due_on(&user, "Water", TODAY).await?;
    for time in ["2026-12-18T10:59:59Z", "2026-12-18T11:01:00Z", "2026-12-18T12:00:00Z"] {
        app.travel_to(at(time));
        send_due_reminders().await?;
    }
    http.assert_nothing_sent();

    app.travel_to(at("2026-12-18T11:00:00Z"));
    send_due_reminders().await?;
    http.assert_sent_count(1);
    http.assert_sent(|request| request.has_header("title", "Task is due today") && request.body() == b"Water");

    Ok(())
}

#[laravel::test]
async fn today_is_the_day_in_the_saved_time_zone(app: Application) -> laravel::Result<()> {
    // Noon on 19 December in Auckland, still the 18th in UTC.
    app.travel_to(at("2026-12-18T23:00:00Z"));
    let http = client::fake();
    let user = User::factory().create().await?;
    daily_reminder(&user, "12:00", "Pacific/Auckland").await?;
    due_on(&user, "On the 18th", "2026-12-18").await?;
    due_on(&user, "On the 19th", "2026-12-19").await?;

    send_due_reminders().await?;

    http.assert_sent_count(1);
    http.assert_sent(|request| request.body() == b"On the 19th");

    Ok(())
}

#[laravel::test]
async fn clock_changes_shift_a_skipped_time_and_send_a_repeated_one_once(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;
    daily_reminder(&user, "02:30", WARSAW).await?;
    due_on(&user, "Spring", "2026-03-29").await?;
    due_on(&user, "Autumn", "2026-10-25").await?;

    // 01:30, then 03:30, with no 02:30 between them.
    app.travel_to(at("2026-03-29T00:30:00Z"));
    send_due_reminders().await?;
    http.assert_nothing_sent();
    app.travel_to(at("2026-03-29T01:30:00Z"));
    send_due_reminders().await?;
    http.assert_sent_count(1);

    // 02:30 twice.
    app.travel_to(at("2026-10-25T00:30:00Z"));
    send_due_reminders().await?;
    app.travel_to(at("2026-10-25T01:30:00Z"));
    send_due_reminders().await?;
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn it_stays_silent_when_paused_off_or_for_inactive_users(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOON));
    let http = client::fake();
    let paused = User::factory().create().await?;
    let mut settings = daily_reminder(&paused, "12:00", WARSAW).await?;
    update!(settings { enabled: false }).await?;
    let off = User::factory().create().await?;
    let mut settings = daily_reminder(&off, "12:00", WARSAW).await?;
    update!(settings {
        daily_reminder_enabled: false
    })
    .await?;
    let inactive = User::factory().inactive().create().await?;
    daily_reminder(&inactive, "12:00", WARSAW).await?;
    for user in [&paused, &off, &inactive] {
        due_on(user, "Water", TODAY).await?;
    }

    send_due_reminders().await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_task_due_in_the_same_minute_sends_its_own_reminder(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOON));
    let http = client::fake();
    let user = User::factory().create().await?;
    daily_reminder(&user, "12:00", WARSAW).await?;
    due_on(&user, "Sometime today", TODAY).await?;
    create!(Task {
        user_id: user.id,
        name: "Lunch",
        due_at: at("2026-12-18T11:00:00Z")
    })
    .await?;

    send_due_reminders().await?;

    http.assert_sent_count(2);
    http.assert_sent(|request| request.has_header("title", "Task is due") && request.body() == b"Lunch");
    http.assert_sent(|request| request.has_header("title", "Task is due today") && request.body() == b"Sometime today");

    Ok(())
}

#[laravel::test]
async fn it_has_no_actions_while_they_are_off(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOON));
    let http = client::fake();
    let user = User::factory().create().await?;
    let mut settings = daily_reminder(&user, "12:00", WARSAW).await?;
    update!(settings { actions_enabled: false }).await?;
    due_on(&user, "Water", TODAY).await?;

    send_due_reminders().await?;

    http.assert_sent_count(1);
    http.assert_sent(|request| request.header("actions").is_none() && request.header("click").is_some());

    Ok(())
}
