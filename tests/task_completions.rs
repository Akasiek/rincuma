//! The "Open" and "Complete" buttons of a reminder.

use app::helpers::reminders::send_due_reminders;
use app::models::User;
use app::models::notification_settings::{NotificationProvider, NotificationSettings};
use app::models::project::Project;
use app::models::task::Task;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

const TOPIC: &str = "https://ntfy.example.com/my-tasks";
const NOW: &str = "2026-12-18T07:00:30Z";
const DUE: &str = "2026-12-18T07:00:00Z";

struct Buttons {
    open: String,
    complete: String,
}

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

async fn user_with_reminders() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    create!(NotificationSettings {
        user_id: user.id,
        provider: NotificationProvider::Ntfy,
        enabled: true,
        url: TOPIC,
    })
    .await?;

    Ok(user)
}

async fn due(user: &User, name: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name,
        due_at: at(DUE)
    })
    .await
}

/// Sends the reminders due at `NOW` and reads the buttons of the only one.
async fn reminder_buttons(app: &Application) -> laravel::Result<Buttons> {
    app.travel_to(at(NOW));
    let http = client::fake();
    send_due_reminders().await?;
    http.assert_sent_count(1);

    let request = http.sent().remove(0);
    let actions = request.header("actions").expect("the reminder has buttons");
    let actions: serde_json::Value = serde_json::from_str(actions)?;
    let url = |index: usize| actions[index]["url"].as_str().expect("a button URL").to_owned();
    let buttons = Buttons {
        open: url(0),
        complete: url(1),
    };

    assert_eq!(
        actions,
        json!([
            { "action": "view", "label": "Open", "url": buttons.open },
            { "action": "http", "label": "Complete", "url": buttons.complete, "method": "POST", "clear": true },
        ])
    );
    assert_eq!(request.header("click"), Some(buttons.open.as_str()));

    Ok(buttons)
}

async fn is_completed(task: &Task) -> laravel::Result<bool> {
    Ok(Task::find_or_fail(task.id).await?.completed_at.is_some())
}

#[laravel::test]
async fn open_leads_to_the_task_in_its_project_or_the_inbox(app: Application) -> laravel::Result<()> {
    let user = user_with_reminders().await?;
    let mut task = due(&user, "Water").await?;
    let in_inbox = reminder_buttons(&app).await?.open;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    update!(task { project_id: project.id }).await?;
    let in_project = reminder_buttons(&app).await?.open;

    assert!(in_inbox.ends_with(&format!("/inbox?task={}", task.id)), "{in_inbox}");
    let project_path = format!("/projects/{}?task={}", project.id, task.id);
    assert!(in_project.ends_with(&project_path), "{in_project}");

    Ok(())
}

#[laravel::test]
async fn complete_works_without_a_login_and_more_than_once(app: Application) -> laravel::Result<()> {
    let user = user_with_reminders().await?;
    let task = due(&user, "Water").await?;
    let complete = reminder_buttons(&app).await?.complete;

    app.post(&complete).await.assert_no_content();
    let completed_at = Task::find_or_fail(task.id).await?.completed_at;
    assert!(completed_at.is_some());

    app.travel_to(at("2026-12-18T08:00:00Z"));
    app.post(&complete).await.assert_no_content();
    assert_eq!(Task::find_or_fail(task.id).await?.completed_at, completed_at);

    Ok(())
}

#[laravel::test]
async fn complete_still_works_after_the_due_date_changes(app: Application) -> laravel::Result<()> {
    let user = user_with_reminders().await?;
    let mut task = due(&user, "Water").await?;
    let complete = reminder_buttons(&app).await?.complete;
    update!(task {
        due_at: None,
        due_on: "2026-12-25".parse::<Date>()?
    })
    .await?;

    app.post(&complete).await.assert_no_content();

    assert!(is_completed(&task).await?);

    Ok(())
}

#[laravel::test]
async fn complete_creates_the_next_occurrence_only_once(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T09:00:00Z"));
    let user = user_with_reminders().await?;
    app.post("/tasks")
        .acting_as(&user)
        .cookie("time_zone", "Europe/Warsaw")
        .from("/inbox")
        .form([
            ("name", "Water"),
            ("due_at", DUE),
            ("recurrence[frequency]", "daily"),
            ("recurrence[interval]", "1"),
        ])
        .await
        .assert_redirect_back_without_errors();
    let complete = reminder_buttons(&app).await?.complete;

    app.post(&complete).await.assert_no_content();
    app.post(&complete).await.assert_no_content();

    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id)
        .get()
        .await?;
    assert_eq!(tasks.len(), 2);
    assert!(tasks[0].completed_at.is_some());
    assert!(tasks[1].completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn expired_and_altered_links_are_refused(app: Application) -> laravel::Result<()> {
    let user = user_with_reminders().await?;
    let task = due(&user, "Water").await?;
    let complete = reminder_buttons(&app).await?.complete;
    let other = due(&user, "Feed the cat").await?;
    let altered = complete.replace(&format!("/tasks/{}/", task.id), &format!("/tasks/{}/", other.id));

    app.post(&altered).await.assert_forbidden();
    app.travel_to(at("2026-12-19T07:00:31Z"));
    app.post(&complete).await.assert_forbidden();

    assert!(!is_completed(&task).await?);
    assert!(!is_completed(&other).await?);

    Ok(())
}

#[laravel::test]
async fn deleted_tasks_and_inactive_users_are_refused(app: Application) -> laravel::Result<()> {
    let mut user = user_with_reminders().await?;
    let mut task = due(&user, "Water").await?;
    let complete = reminder_buttons(&app).await?.complete;

    update!(user { is_active: false }).await?;
    app.post(&complete).await.assert_not_found();

    update!(user { is_active: true }).await?;
    update!(task {
        deleted_at: laravel::now()
    })
    .await?;
    app.post(&complete).await.assert_not_found();

    assert!(!is_completed(&task).await?);

    Ok(())
}
