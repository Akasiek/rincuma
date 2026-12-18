use app::models::User;
use app::models::project::Project;
use app::models::tag::Tag;
use app::models::task::{Priority, Task};
use app::models::task_series::{SeriesEnd, SeriesFrequency, TaskSeries};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;

type Form = Vec<(&'static str, String)>;

/// Thursday 17 December 2026, 10:00 in Warsaw.
const NOW: &str = "2026-12-17T09:00:00Z";
/// Friday 18 December 2026, 08:00 in Warsaw.
const DUE: &str = "2026-12-18T07:00:00Z";
const WARSAW: &str = "Europe/Warsaw";

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

fn local(time: &str) -> DateTime {
    time.parse().expect("a valid local date and time")
}

fn rule(frequency: &str, interval: u32) -> Form {
    vec![
        ("recurrence[frequency]", frequency.to_owned()),
        ("recurrence[interval]", interval.to_string()),
    ]
}

fn with(mut form: Form, more: &[(&'static str, &str)]) -> Form {
    form.extend(more.iter().map(|(key, value)| (*key, (*value).to_owned())));
    form
}

/// Creates a task due at `DUE` with `recurrence`, as the task form does.
async fn repeating(app: &Application, user: &User, name: &str, recurrence: Form) -> laravel::Result<Task> {
    let form = with(recurrence, &[("name", name), ("due_at", DUE)]);
    app.post("/tasks")
        .acting_as(user)
        .cookie("time_zone", WARSAW)
        .from("/inbox")
        .form(form)
        .await
        .assert_redirect_back_without_errors();

    latest(user).await
}

/// Saves the task form for `task`; the form always sends every field, the rule included.
async fn save(app: &Application, user: &User, task: &Task, form: Form) -> TestResponse {
    app.put(format!("/tasks/{}", task.id))
        .acting_as(user)
        .cookie("time_zone", WARSAW)
        .from("/inbox")
        .form(form)
        .await
}

async fn complete(app: &Application, user: &User, task: &Task) -> TestResponse {
    app.post(format!("/tasks/{}/complete", task.id))
        .acting_as(user)
        .from("/inbox")
        .await
}

async fn reopen(app: &Application, user: &User, task: &Task) -> TestResponse {
    app.delete(format!("/tasks/{}/complete", task.id))
        .acting_as(user)
        .from("/inbox")
        .await
}

async fn latest(user: &User) -> laravel::Result<Task> {
    Ok(Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id.desc())
        .first()
        .await?
        .expect("the user has a task"))
}

async fn fresh(task: &Task) -> laravel::Result<Task> {
    Task::find_or_fail(task.id).await
}

async fn series_of(task: &Task) -> laravel::Result<TaskSeries> {
    TaskSeries::find_or_fail(fresh(task).await?.series_id.expect("the task repeats")).await
}

async fn task_count(user: &User) -> laravel::Result<u64> {
    Task::query().filter(Task::user_id.eq(user.id)).count().await
}

#[laravel::test]
async fn a_rule_starts_a_series_in_the_viewers_time_zone(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;

    let task = repeating(&app, &user, "Water", rule("daily", 2)).await?;

    let series = series_of(&task).await?;
    assert_eq!(series.frequency, SeriesFrequency::Daily);
    assert_eq!(series.interval, 2);
    assert_eq!(series.time_zone, WARSAW);
    assert_eq!(series.anchor, local("2026-12-18T08:00:00"));
    assert_eq!(series.ends, SeriesEnd::Never);
    assert_eq!((series.latest_task_id, series.occurrence_count), (Some(task.id), 1));
    assert_eq!(task.scheduled_at, Some(at(DUE)));

    Ok(())
}

#[laravel::test]
async fn only_tasks_with_a_due_time_repeat(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let without_time = with(rule("daily", 1), &[("name", "Water"), ("due_on", "2026-12-18")]);
    let without_due = with(rule("daily", 1), &[("name", "Water")]);

    for form in [without_time, without_due] {
        app.post("/tasks")
            .acting_as(&user)
            .from("/inbox")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&["recurrence"]);
    }

    app.assert_database_empty("tasks").await;
    app.assert_database_empty("task_series").await;

    Ok(())
}

#[laravel::test]
async fn invalid_rules_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rejected = [
        rule("daily", 0),
        with(rule("weekly", 1), &[("recurrence[weekdays][]", "8")]),
        with(
            rule("weekly", 1),
            &[("recurrence[weekdays][]", "1"), ("recurrence[weekdays][]", "1")],
        ),
        with(
            rule("monthly", 1),
            &[("recurrence[month_ordinal]", "6"), ("recurrence[month_weekday]", "5")],
        ),
        with(
            rule("daily", 1),
            &[("recurrence[ends]", "after"), ("recurrence[ends_after]", "0")],
        ),
        with(rule("daily", 1), &[("recurrence[ends]", "on")]),
    ];

    for recurrence in rejected {
        app.post("/tasks")
            .acting_as(&user)
            .from("/inbox")
            .form(with(recurrence, &[("name", "Water"), ("due_at", DUE)]))
            .await
            .assert_redirect_back_with_errors(&["recurrence"]);
    }

    app.assert_database_empty("tasks").await;
    app.assert_database_empty("task_series").await;

    Ok(())
}

#[laravel::test]
async fn completing_copies_the_task_into_the_next_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    let chore = create!(Tag {
        user_id: user.id,
        name: "chore"
    })
    .await?;
    let (project_id, tag_id) = (project.id.to_string(), chore.id.to_string());
    let form = with(
        rule("daily", 1),
        &[
            ("description", "- [x] Fill the can\n- [ ] Water"),
            ("priority", "high"),
            ("project_id", &project_id),
            ("tag_ids[]", &tag_id),
        ],
    );
    let task = repeating(&app, &user, "Water", form).await?;
    // Moving this occurrence doesn't move the series: the next one follows the original slot.
    let moved = with(
        rule("daily", 1),
        &[
            ("name", "Water"),
            ("due_at", "2026-12-18T15:00:00Z"),
            ("description", "- [x] Fill the can\n- [ ] Water"),
            ("priority", "high"),
            ("project_id", &project_id),
            ("tag_ids[]", &tag_id),
        ],
    );
    save(&app, &user, &task, moved)
        .await
        .assert_redirect_back_without_errors();

    complete(&app, &user, &task).await.assert_redirect_back_without_errors();

    let next = latest(&user).await?;
    assert_ne!(next.id, task.id);
    assert_eq!(next.name, "Water");
    assert_eq!(next.description.as_deref(), Some("- [ ] Fill the can\n- [ ] Water"));
    assert_eq!(next.priority, Priority::High);
    assert_eq!(next.project_id, Some(project.id));
    assert_eq!(next.due_at, Some(at("2026-12-19T07:00:00Z")));
    assert_eq!(next.scheduled_at, next.due_at);
    assert_eq!((next.predecessor_task_id, next.completed_at), (Some(task.id), None));
    app.assert_database_has("task_tags", json!({ "task_id": next.id, "tag_id": chore.id }))
        .await;
    let series = series_of(&task).await?;
    assert_eq!((series.latest_task_id, series.occurrence_count), (Some(next.id), 2));

    complete(&app, &user, &task).await.assert_redirect_back_without_errors();
    assert_eq!(task_count(&user).await?, 2);

    Ok(())
}

#[laravel::test]
async fn late_completion_skips_elapsed_slots(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 2)).await?;

    app.travel_to(at("2026-12-23T12:00:00Z"));
    complete(&app, &user, &task).await;

    assert_eq!(latest(&user).await?.due_at, Some(at("2026-12-24T07:00:00Z")));
    assert_eq!(series_of(&task).await?.occurrence_count, 2);

    Ok(())
}

#[laravel::test]
async fn a_series_ends_on_its_date_or_count(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let on_date = with(
        rule("daily", 1),
        &[("recurrence[ends]", "on"), ("recurrence[ends_on]", "2026-12-18")],
    );
    let after_one = with(
        rule("daily", 1),
        &[("recurrence[ends]", "after"), ("recurrence[ends_after]", "1")],
    );

    for recurrence in [on_date, after_one] {
        let task = repeating(&app, &user, "Water", recurrence).await?;
        complete(&app, &user, &task).await.assert_redirect_back_without_errors();
        assert_eq!(latest(&user).await?.id, task.id);
    }

    Ok(())
}

#[laravel::test]
async fn weekdays_and_monthly_weekdays_schedule_the_next_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let weekdays = with(
        rule("weekly", 1),
        &[("recurrence[weekdays][]", "5"), ("recurrence[weekdays][]", "1")],
    );
    let last_friday = with(
        rule("monthly", 1),
        &[("recurrence[month_ordinal]", "-1"), ("recurrence[month_weekday]", "5")],
    );

    let weekly = repeating(&app, &user, "Weekly", weekdays).await?;
    complete(&app, &user, &weekly).await;
    // Friday the 18th is followed by Monday the 21st.
    assert_eq!(latest(&user).await?.due_at, Some(at("2026-12-21T07:00:00Z")));
    assert_eq!(series_of(&weekly).await?.weekdays.map(|days| days.0), Some(vec![1, 5]));

    let monthly = repeating(&app, &user, "Monthly", last_friday).await?;
    complete(&app, &user, &monthly).await;
    assert_eq!(latest(&user).await?.due_at, Some(at("2026-12-25T07:00:00Z")));

    Ok(())
}

#[laravel::test]
async fn changing_the_rule_reanchors_and_marks_the_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    let form = with(
        rule("daily", 3),
        &[("name", "Water"), ("due_at", "2026-12-20T17:00:00Z")],
    );

    save(&app, &user, &task, form)
        .await
        .assert_redirect_back_without_errors();

    let series = series_of(&task).await?;
    assert_eq!((series.interval, series.anchor), (3, local("2026-12-20T18:00:00")));
    let task = fresh(&task).await?;
    assert_eq!(task.scheduled_at, Some(at("2026-12-20T17:00:00Z")));
    assert!(task.recurrence_modified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_unchanged_rule_keeps_the_anchor(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    // Friday is the anchor's weekday, so choosing it alone is the plain weekly rule.
    let task = repeating(&app, &user, "Water", rule("weekly", 1)).await?;
    let same_rule = with(
        rule("weekly", 1),
        &[("recurrence[weekdays][]", "5"), ("name", "Water"), ("due_at", DUE)],
    );

    save(&app, &user, &task, same_rule)
        .await
        .assert_redirect_back_without_errors();
    let moved = with(
        rule("weekly", 1),
        &[("name", "Water"), ("due_at", "2026-12-19T07:00:00Z")],
    );
    save(&app, &user, &task, moved)
        .await
        .assert_redirect_back_without_errors();

    let series = series_of(&task).await?;
    assert_eq!((series.anchor, series.weekdays), (local("2026-12-18T08:00:00"), None));
    assert_eq!(fresh(&task).await?.scheduled_at, Some(at(DUE)));

    Ok(())
}

#[laravel::test]
async fn a_count_limit_cannot_drop_below_the_created_occurrences(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    let due_at = next.due_at.expect("the next occurrence is due").to_string();
    let lower = with(
        rule("daily", 1),
        &[
            ("recurrence[ends]", "after"),
            ("recurrence[ends_after]", "1"),
            ("name", "Water"),
            ("due_at", &due_at),
        ],
    );

    save(&app, &user, &next, lower)
        .await
        .assert_redirect_back_with_errors(&["recurrence"]);

    assert_eq!(series_of(&next).await?.ends, SeriesEnd::Never);

    Ok(())
}

#[laravel::test]
async fn turning_repeat_off_stops_the_series_and_a_new_rule_starts_another(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    let series = series_of(&task).await?;

    let off: Form = with(Vec::new(), &[("name", "Water"), ("due_at", DUE)]);
    save(&app, &user, &task, off)
        .await
        .assert_redirect_back_without_errors();

    assert!(TaskSeries::find_or_fail(series.id).await?.stopped_at.is_some());
    let detached = fresh(&task).await?;
    assert_eq!((detached.series_id, detached.scheduled_at), (None, None));

    let again = with(rule("daily", 1), &[("name", "Water"), ("due_at", DUE)]);
    save(&app, &user, &task, again)
        .await
        .assert_redirect_back_without_errors();
    let restarted = series_of(&task).await?;
    assert_ne!(restarted.id, series.id);
    assert_eq!(restarted.occurrence_count, 1);

    Ok(())
}

#[laravel::test]
async fn only_the_active_occurrence_changes_its_rule(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;

    let with_rule = with(rule("daily", 2), &[("name", "Watered"), ("due_at", DUE)]);
    save(&app, &user, &task, with_rule)
        .await
        .assert_redirect_back_with_errors(&["recurrence"]);
    // The editor sends no rule for a completed occurrence, which only edits it.
    let without_rule: Form = with(Vec::new(), &[("name", "Watered"), ("due_at", DUE)]);
    save(&app, &user, &task, without_rule)
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(fresh(&task).await?.name, "Watered");
    let series = series_of(&task).await?;
    assert_eq!((series.interval, series.stopped_at), (1, None));

    Ok(())
}

#[laravel::test]
async fn reopening_removes_the_untouched_next_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;

    reopen(&app, &user, &task).await.assert_redirect_back_without_errors();

    app.assert_database_missing("tasks", json!({ "id": next.id })).await;
    assert_eq!(fresh(&task).await?.completed_at, None);
    let series = series_of(&task).await?;
    assert_eq!((series.latest_task_id, series.occurrence_count), (Some(task.id), 1));

    Ok(())
}

#[laravel::test]
async fn an_edited_next_occurrence_blocks_reopening(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    let next_due = next.due_at.expect("the next occurrence is due").to_string();

    // Saving the form without changes doesn't count as an edit.
    let unchanged = with(rule("daily", 1), &[("name", "Water"), ("due_at", &next_due)]);
    save(&app, &user, &next, unchanged)
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(fresh(&next).await?.recurrence_modified_at, None);

    let renamed = with(rule("daily", 1), &[("name", "Water twice"), ("due_at", &next_due)]);
    save(&app, &user, &next, renamed)
        .await
        .assert_redirect_back_without_errors();
    reopen(&app, &user, &task)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);

    assert!(fresh(&task).await?.completed_at.is_some());
    assert_eq!(series_of(&task).await?.occurrence_count, 2);

    Ok(())
}

#[laravel::test]
async fn a_checklist_tick_counts_as_an_edit(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let form = with(rule("daily", 1), &[("description", "- [ ] Water")]);
    let task = repeating(&app, &user, "Water", form).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;

    app.put(format!("/tasks/{}/description", next.id))
        .acting_as(&user)
        .from("/inbox")
        .form([("description", "- [x] Water")])
        .await
        .assert_redirect_back_without_errors();

    reopen(&app, &user, &task)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);

    Ok(())
}

#[laravel::test]
async fn only_the_latest_completed_occurrence_reopens(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let first = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &first).await;
    let second = latest(&user).await?;
    complete(&app, &user, &second).await;

    reopen(&app, &user, &first)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);
    reopen(&app, &user, &second).await.assert_redirect_back_without_errors();

    assert_eq!(task_count(&user).await?, 2);

    Ok(())
}

#[laravel::test]
async fn an_ended_series_reopens_its_last_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let once = with(
        rule("daily", 1),
        &[("recurrence[ends]", "after"), ("recurrence[ends_after]", "1")],
    );
    let task = repeating(&app, &user, "Water", once).await?;
    complete(&app, &user, &task).await;

    reopen(&app, &user, &task).await.assert_redirect_back_without_errors();

    assert_eq!(fresh(&task).await?.completed_at, None);
    assert_eq!(series_of(&task).await?.occurrence_count, 1);

    Ok(())
}

#[laravel::test]
async fn deleting_the_active_occurrence_stops_the_series_until_undone(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    let address = format!("/tasks/{}", task.id);

    app.delete(&address).acting_as(&user).from("/inbox").await;
    let deleted = fresh(&task).await?;
    let series = series_of(&task).await?;
    assert_eq!(series.stopped_at, deleted.deleted_at);
    assert_eq!(deleted.stopped_series_id, Some(series.id));
    complete(&app, &user, &deleted).await.assert_not_found();

    let deleted_at = deleted.deleted_at.expect("the task is deleted").to_string();
    app.post(format!("{address}/restore"))
        .acting_as(&user)
        .from("/inbox")
        .form([("deleted_at", deleted_at)])
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(series_of(&task).await?.stopped_at, None);
    complete(&app, &user, &task).await.assert_redirect_back_without_errors();
    assert_eq!(task_count(&user).await?, 2);

    Ok(())
}

#[laravel::test]
async fn lists_show_only_the_latest_completed_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    let project_id = project.id.to_string();
    let first = repeating(
        &app,
        &user,
        "Water",
        with(rule("daily", 1), &[("project_id", &project_id)]),
    )
    .await?;
    complete(&app, &user, &first).await;
    let second = latest(&user).await?;
    complete(&app, &user, &second).await;
    let third = latest(&user).await?;

    app.get("/completed")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 1)
        .has_count("groups.0.tasks", 1)
        .equals("groups.0.tasks.0.id", second.id);
    app.get(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("groups.0.tasks.0.id", third.id)
        .equals("groups.0.tasks.0.series.frequency", "daily")
        .equals("groups.0.tasks.0.series.latest_task_id", third.id)
        .equals("groups.1.key", "completed")
        .has_count("groups.1.tasks", 1);

    Ok(())
}

// The legacy race tests ran two transactions at once. Tests here share one transaction, so each
// race gets a test of the order that wins.

#[laravel::test]
async fn undo_after_the_next_occurrence_is_edited_keeps_the_edit(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    let next_due = next.due_at.expect("the next occurrence is due").to_string();
    let edit = with(rule("daily", 1), &[("name", "Water twice"), ("due_at", &next_due)]);

    save(&app, &user, &next, edit)
        .await
        .assert_redirect_back_without_errors();
    reopen(&app, &user, &task)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);

    assert_eq!(fresh(&next).await?.name, "Water twice");

    Ok(())
}

#[laravel::test]
async fn an_edit_after_undo_finds_no_next_occurrence(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    let next_due = next.due_at.expect("the next occurrence is due").to_string();
    let edit = with(rule("daily", 1), &[("name", "Water twice"), ("due_at", &next_due)]);

    reopen(&app, &user, &task).await.assert_redirect_back_without_errors();
    save(&app, &user, &next, edit).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_repeated_undo_changes_nothing(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;

    reopen(&app, &user, &task).await.assert_redirect_back_without_errors();
    reopen(&app, &user, &task).await.assert_redirect_back_without_errors();

    assert_eq!(task_count(&user).await?, 1);
    assert_eq!(series_of(&task).await?.occurrence_count, 1);

    Ok(())
}

#[laravel::test]
async fn undo_after_the_next_occurrence_is_completed_fails(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    complete(&app, &user, &next).await;

    reopen(&app, &user, &task)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);

    assert_eq!(task_count(&user).await?, 3);
    assert_eq!(series_of(&task).await?.occurrence_count, 3);

    Ok(())
}

#[laravel::test]
async fn undo_after_the_next_occurrence_is_deleted_fails(app: Application) -> laravel::Result<()> {
    app.travel_to(at(NOW));
    let user = User::factory().create().await?;
    let task = repeating(&app, &user, "Water", rule("daily", 1)).await?;
    complete(&app, &user, &task).await;
    let next = latest(&user).await?;
    app.delete(format!("/tasks/{}", next.id))
        .acting_as(&user)
        .from("/inbox")
        .await;

    reopen(&app, &user, &task)
        .await
        .assert_redirect_back_with_errors(&["completed_at"]);

    assert!(fresh(&next).await?.deleted_at.is_some());

    Ok(())
}
