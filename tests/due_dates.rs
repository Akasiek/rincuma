use app::models::User;
use app::models::task::Task;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::json;

/// Thursday 17 December 2026, noon UTC.
const NOW: &str = "2026-12-17T12:00:00Z";

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

fn on(day: &str) -> Date {
    day.parse().expect("a valid date")
}

async fn due_at(user: &User, name: &str, due_at: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name,
        due_at: at(due_at)
    })
    .await
}

async fn due_on(user: &User, name: &str, due_on: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name,
        due_on: on(due_on)
    })
    .await
}

#[laravel::test]
async fn users_save_a_due_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task {
        user_id: user.id,
        name: "Water"
    })
    .await?;
    let address = format!("/tasks/{}", task.id);

    app.put(&address)
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Water"), ("due_on", "2026-12-20")])
        .await
        .assert_redirect_back_without_errors();
    let saved = Task::find_or_fail(task.id).await?;
    assert_eq!((saved.due_at, saved.due_on), (None, Some(on("2026-12-20"))));

    app.put(&address)
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Water"), ("due_at", "2026-12-20T14:00:00+01:00")])
        .await
        .assert_redirect_back_without_errors();
    let saved = Task::find_or_fail(task.id).await?;
    assert_eq!((saved.due_at, saved.due_on), (Some(at("2026-12-20T13:00:00Z")), None));

    app.put(&address)
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Water")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("tasks", json!({ "id": task.id, "due_at": null, "due_on": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn invalid_due_dates_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rejected = [
        (
            vec![("due_at", "2026-12-20T14:00:00Z"), ("due_on", "2026-12-20")],
            "due_at",
        ),
        (vec![("due_at", "tomorrow")], "due_at"),
        (vec![("due_on", "2026-02-30")], "due_on"),
    ];

    for (mut form, field) in rejected {
        form.push(("name", "Water"));
        app.post("/tasks")
            .acting_as(&user)
            .from("/inbox")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn today_lists_the_viewers_day_and_active_overdue_tasks(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    // In Warsaw (UTC+1), today runs from 23:00 UTC yesterday to 23:00 UTC today.
    due_at(&user, "Late tonight", "2026-12-17T22:59:00Z").await?;
    due_at(&user, "After midnight", "2026-12-17T23:00:00Z").await?;
    due_on(&user, "Today", "2026-12-17").await?;
    due_on(&user, "Tomorrow", "2026-12-18").await?;
    due_at(&user, "Overdue timed", "2026-12-15T09:00:00Z").await?;
    due_on(&user, "Overdue date", "2026-12-16").await?;
    create!(Task {
        user_id: user.id,
        name: "Done overdue",
        due_on: on("2026-12-16"),
        completed_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Done today",
        due_on: on("2026-12-17"),
        completed_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Gone",
        due_on: on("2026-12-17"),
        deleted_at: laravel::now()
    })
    .await?;
    due_on(&other, "Theirs", "2026-12-17").await?;
    create!(Task {
        user_id: user.id,
        name: "No date"
    })
    .await?;

    app.get("/today")
        .acting_as(&user)
        .cookie("time_zone", "Europe/Warsaw")
        .await
        .assert_inertia()
        .equals("view", "today")
        .has_count("groups", 3)
        .equals("groups.0.key", "overdue")
        .equals("groups.0.label", "Overdue")
        .has_count("groups.0.tasks", 2)
        .equals("groups.0.tasks.0.name", "Overdue timed")
        .equals("groups.0.tasks.1.name", "Overdue date")
        .equals("groups.1.key", "2026-12-17")
        .equals("groups.1.label", "Today, Thursday 17 December")
        .has_count("groups.1.tasks", 2)
        .equals("groups.1.tasks.0.name", "Today")
        .equals("groups.1.tasks.1.name", "Late tonight")
        .equals("groups.2.key", "completed")
        .has_count("groups.2.tasks", 1)
        .equals("groups.2.tasks.0.name", "Done today")
        .equals("sidebar.counts.today", 4);

    Ok(())
}

#[laravel::test]
async fn due_days_follow_the_viewers_calendar(app: Application) -> laravel::Result<()> {
    // 01:00 on Friday in Kiritimati (UTC+14), midnight on Thursday in Pago Pago (UTC-11).
    app.travel_to(at("2026-12-17T11:00:00Z"));
    let user = User::factory().create().await?;
    due_on(&user, "Friday", "2026-12-18").await?;
    due_on(&user, "Thursday", "2026-12-17").await?;
    due_at(&user, "Morning", "2026-12-17T10:30:00Z").await?;
    let today = |time_zone: &'static str| app.get("/today").acting_as(&user).cookie("time_zone", time_zone);

    today("Pacific/Kiritimati")
        .await
        .assert_inertia()
        .has_count("groups", 2)
        .equals("groups.0.key", "overdue")
        .equals("groups.0.tasks.0.name", "Thursday")
        .equals("groups.1.key", "2026-12-18")
        .equals("groups.1.label", "Today, Friday 18 December")
        .equals("groups.1.tasks.0.name", "Friday")
        .equals("groups.1.tasks.1.name", "Morning");
    today("Pacific/Pago_Pago")
        .await
        .assert_inertia()
        .has_count("groups", 2)
        .equals("groups.0.tasks.0.name", "Morning")
        .equals("groups.1.key", "2026-12-17")
        .has_count("groups.1.tasks", 1)
        .equals("groups.1.tasks.0.name", "Thursday");
    // An unknown zone falls back to UTC.
    today("Mars/Olympus_Mons")
        .await
        .assert_inertia()
        .has_count("groups", 1)
        .equals("groups.0.key", "2026-12-17")
        .equals("groups.0.tasks.0.name", "Thursday")
        .equals("groups.0.tasks.1.name", "Morning");

    Ok(())
}

#[laravel::test]
async fn the_next_days_views_end_at_their_last_day(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    due_on(&user, "First on the 7th day", "2026-12-23").await?;
    due_on(&user, "Second on the 7th day", "2026-12-23").await?;
    due_on(&user, "8th day", "2026-12-24").await?;
    due_on(&user, "30th day", "2027-01-15").await?;
    due_on(&user, "31st day", "2027-01-16").await?;

    app.get("/this-week")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("view", "next-seven-days")
        .has_count("groups", 1)
        .equals("groups.0.tasks.0.name", "First on the 7th day")
        .equals("groups.0.tasks.1.name", "Second on the 7th day")
        .equals("sidebar.counts.next-seven-days", 2)
        .equals("sidebar.counts.next-thirty-days", 4);
    app.get("/next-30-days")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 3)
        .equals("groups.1.label", "Thursday 24 December")
        .equals("groups.2.key", "2027-01-15")
        .equals("groups.2.label", "Friday 15 January 2027")
        .equals("groups.2.tasks.0.name", "30th day");

    Ok(())
}

#[laravel::test]
async fn the_inbox_groups_tasks_by_due_day(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    create!(Task {
        user_id: user.id,
        name: "Someday"
    })
    .await?;
    due_on(&user, "Tomorrow", "2026-12-18").await?;
    due_on(&user, "Yesterday", "2026-12-16").await?;

    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 3)
        .equals("groups.0.key", "overdue")
        .equals("groups.0.tasks.0.name", "Yesterday")
        .equals("groups.1.label", "Tomorrow, Friday 18 December")
        .equals("groups.2.key", "no-date")
        .equals("groups.2.label", "No date")
        .equals("groups.2.tasks.0.name", "Someday");

    Ok(())
}

#[laravel::test]
async fn completed_groups_tasks_by_completion_day(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let completed = [
        ("Long ago", "2025-03-01T10:00:00Z"),
        ("Yesterday", "2026-12-16T09:00:00Z"),
        ("This morning", "2026-12-17T09:00:00Z"),
        ("Just after midnight in Warsaw", "2026-12-16T23:30:00Z"),
    ];
    for (name, completed_at) in completed {
        create!(Task {
            user_id: user.id,
            name: name,
            completed_at: at(completed_at)
        })
        .await?;
    }
    create!(Task {
        user_id: user.id,
        name: "Active"
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Gone",
        completed_at: laravel::now(),
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/completed")
        .acting_as(&user)
        .cookie("time_zone", "Europe/Warsaw")
        .await
        .assert_inertia()
        .has_count("groups", 3)
        .equals("groups.0.label", "Today, Thursday 17 December")
        .equals("groups.0.tasks.0.name", "This morning")
        .equals("groups.0.tasks.1.name", "Just after midnight in Warsaw")
        .equals("groups.1.label", "Yesterday, Wednesday 16 December")
        .equals("groups.2.key", "2025-03-01")
        .equals("groups.2.label", "Saturday 1 March 2025");

    Ok(())
}
