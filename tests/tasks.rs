use app::models::User;
use app::models::project::Project;
use app::models::tag::Tag;
use app::models::task::Task;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn task(user: &User, name: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        name: name
    })
    .await
}

async fn project(user: &User, name: &str) -> laravel::Result<Project> {
    create!(Project {
        user_id: user.id,
        name: name
    })
    .await
}

async fn tag(user: &User, name: &str) -> laravel::Result<Tag> {
    create!(Tag {
        user_id: user.id,
        name: name
    })
    .await
}

async fn deleted_at(task: &Task) -> laravel::Result<String> {
    let task = Task::find_or_fail(task.id).await?;

    Ok(task.deleted_at.expect("the task is deleted").to_string())
}

#[laravel::test]
async fn users_create_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "Home").await?;
    let chore = tag(&user, "chore").await?;
    let (project_id, tag_id) = (project.id.to_string(), chore.id.to_string());

    app.post("/tasks")
        .acting_as(&user)
        .from("/inbox")
        .form([
            ("name", "  Water the plants  "),
            ("description", "- [ ] Basil"),
            ("priority", "high"),
            ("project_id", project_id.as_str()),
            ("tag_ids[]", tag_id.as_str()),
        ])
        .await
        .assert_redirect_to("/inbox");

    app.assert_database_has(
        "tasks",
        json!({
            "user_id": user.id,
            "name": "Water the plants",
            "description": "- [ ] Basil",
            "priority": "high",
            "project_id": project.id,
            "completed_at": null,
            "deleted_at": null,
        }),
    )
    .await;
    app.assert_database_has("task_tags", json!({ "tag_id": chore.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_task_needs_only_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Call mum"), ("description", ""), ("project_id", "")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tasks",
        json!({ "name": "Call mum", "description": null, "priority": "none", "project_id": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn invalid_tasks_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let archived = create!(Project {
        user_id: user.id,
        name: "Old",
        archived_at: laravel::now()
    })
    .await?;
    let foreign_project = project(&other, "Theirs").await?;
    let own_tag = tag(&user, "chore").await?;
    let foreign_tag = tag(&other, "theirs").await?;
    let long_name = "a".repeat(256);
    let (archived, foreign_project) = (archived.id.to_string(), foreign_project.id.to_string());
    let (own_tag, foreign_tag) = (own_tag.id.to_string(), foreign_tag.id.to_string());
    let rejected = [
        (vec![("name", "")], "name"),
        (vec![("name", long_name.as_str())], "name"),
        (vec![("name", "Task"), ("priority", "someday")], "priority"),
        (vec![("name", "Task"), ("project_id", archived.as_str())], "project_id"),
        (
            vec![("name", "Task"), ("project_id", foreign_project.as_str())],
            "project_id",
        ),
        (vec![("name", "Task"), ("project_id", "999")], "project_id"),
        (vec![("name", "Task"), ("tag_ids[]", foreign_tag.as_str())], "tag_ids"),
        (
            vec![
                ("name", "Task"),
                ("tag_ids[]", own_tag.as_str()),
                ("tag_ids[]", own_tag.as_str()),
            ],
            "tag_ids",
        ),
    ];

    for (form, field) in rejected {
        app.post("/tasks")
            .acting_as(&user)
            .from("/inbox")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    // The task form's error card shows these after the field label.
    for (name, message) in [
        ("", "Enter a task name."),
        (long_name.as_str(), "must not exceed 255 bytes"),
    ] {
        app.post("/tasks")
            .acting_as(&user)
            .from("/inbox")
            .form([("name", name)])
            .await
            .assert_invalid_messages(&[("name", message)]);
    }

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn users_update_every_field_of_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task(&user, "Water").await?;
    let chore = tag(&user, "chore").await?;
    let garden = tag(&user, "garden").await?;
    task.tags().attach(&chore).await?;
    let garden_id = garden.id.to_string();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .from("/inbox")
        .form([
            ("name", "Water the plants"),
            ("priority", "low"),
            ("tag_ids[]", garden_id.as_str()),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "name": "Water the plants", "priority": "low", "description": null }),
    )
    .await;
    app.assert_database_missing("task_tags", json!({ "tag_id": chore.id }))
        .await;
    app.assert_database_has("task_tags", json!({ "task_id": task.id, "tag_id": garden.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_task_may_keep_a_project_archived_after_it_was_set(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Old",
        archived_at: laravel::now()
    })
    .await?;
    let task = create!(Task {
        user_id: user.id,
        name: "Water",
        project_id: project.id
    })
    .await?;
    let project_id = project.id.to_string();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .from(&format!("/projects/{}", project.id))
        .form([("name", "Water the plants"), ("project_id", project_id.as_str())])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "name": "Water the plants", "project_id": project.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_checklist_tick_saves_only_the_description(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task {
        user_id: user.id,
        name: "Shop",
        description: "- [ ] Milk"
    })
    .await?;

    app.put(format!("/tasks/{}/description", task.id))
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Changed"), ("description", "- [x] Milk")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "name": "Shop", "description": "- [x] Milk" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn completing_and_reopening_can_be_repeated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task(&user, "Water").await?;
    let path = format!("/tasks/{}/complete", task.id);

    for _ in 0..2 {
        app.post(&path)
            .acting_as(&user)
            .from("/inbox")
            .await
            .assert_redirect_to("/inbox");
    }
    app.assert_database_missing("tasks", json!({ "id": task.id, "completed_at": null }))
        .await;

    for _ in 0..2 {
        app.delete(&path)
            .acting_as(&user)
            .from("/inbox")
            .await
            .assert_redirect_to("/inbox");
    }
    app.assert_database_has("tasks", json!({ "id": task.id, "completed_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_delete_a_task_and_undo_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task(&user, "Water").await?;

    let page = app
        .delete(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .from("/inbox")
        .follow_redirects()
        .await
        .assert_inertia();
    app.assert_database_missing("tasks", json!({ "id": task.id, "deleted_at": null }))
        .await;

    // Undo sends back what the toast got, which must match the stored time exactly.
    let deleted_at = page.page().flash["task_deleted"]["deleted_at"]
        .as_str()
        .expect("the deletion is flashed")
        .to_owned();
    page.flash("task_deleted.id", task.id);
    app.post(format!("/tasks/{}/restore", task.id))
        .acting_as(&user)
        .from("/inbox")
        .form([("deleted_at", deleted_at.as_str())])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("tasks", json!({ "id": task.id, "deleted_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn undo_fails_for_a_changed_or_expired_deletion(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task(&user, "Water").await?;
    let restore = format!("/tasks/{}/restore", task.id);

    app.delete(format!("/tasks/{}", task.id)).acting_as(&user).await;
    let deleted_at = deleted_at(&task).await?;

    app.post(&restore)
        .acting_as(&user)
        .from("/inbox")
        .form([("deleted_at", "2026-01-01T00:00:00Z")])
        .await
        .assert_redirect_back_with_errors(&["deleted_at"]);

    app.travel(11.minutes());
    app.post(&restore)
        .acting_as(&user)
        .from("/inbox")
        .form([("deleted_at", deleted_at.as_str())])
        .await
        .assert_redirect_back_with_errors(&["deleted_at"]);

    app.assert_database_missing("tasks", json!({ "id": task.id, "deleted_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_restored_task_cant_be_restored_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task(&user, "Water").await?;
    let restore = format!("/tasks/{}/restore", task.id);

    app.delete(format!("/tasks/{}", task.id)).acting_as(&user).await;
    let deleted_at = deleted_at(&task).await?;
    app.post(&restore)
        .acting_as(&user)
        .form([("deleted_at", deleted_at.as_str())])
        .await;

    app.post(&restore)
        .acting_as(&user)
        .from("/inbox")
        .form([("deleted_at", deleted_at.as_str())])
        .await
        .assert_redirect_back_with_errors(&["deleted_at"]);

    Ok(())
}

#[laravel::test]
async fn other_users_and_deleted_tasks_are_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let user = User::factory().create().await?;
    let task = task(&owner, "Water").await?;
    let path = format!("/tasks/{}", task.id);

    app.get(format!("/inbox?task={}", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.put(&path)
        .acting_as(&user)
        .form([("name", "Mine")])
        .await
        .assert_not_found();
    app.put(format!("{path}/description"))
        .acting_as(&user)
        .form([("description", "Mine")])
        .await
        .assert_not_found();
    app.post(format!("{path}/complete"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(format!("{path}/complete"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&user).await.assert_not_found();
    app.post(format!("{path}/restore"))
        .acting_as(&user)
        .form([("deleted_at", "2026-01-01T00:00:00Z")])
        .await
        .assert_not_found();
    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "name": "Water", "completed_at": null, "deleted_at": null }),
    )
    .await;

    app.delete(&path).acting_as(&owner).await;
    app.put(&path)
        .acting_as(&owner)
        .form([("name", "Changed")])
        .await
        .assert_not_found();
    app.post(format!("{path}/complete"))
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn deleting_a_project_or_tag_keeps_its_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "Home").await?;
    let chore = tag(&user, "chore").await?;
    let task = create!(Task {
        user_id: user.id,
        name: "Water",
        project_id: project.id
    })
    .await?;
    task.tags().attach(&chore).await?;

    app.delete(format!("/projects/{}", project.id)).acting_as(&user).await;
    app.delete(format!("/tags/{}", chore.id)).acting_as(&user).await;

    app.assert_database_has("tasks", json!({ "id": task.id, "project_id": null }))
        .await;
    app.assert_database_empty("task_tags").await;

    Ok(())
}

#[laravel::test]
async fn task_lists_show_tasks_newest_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let project = project(&user, "Home").await?;
    let chore = tag(&user, "chore").await?;
    let older = task(&user, "Older").await?;
    let newer = create!(Task {
        user_id: user.id,
        name: "Newer",
        project_id: project.id
    })
    .await?;
    older.tags().attach(&chore).await?;
    newer.tags().attach(&chore).await?;
    task(&other, "Theirs").await?;
    create!(Task {
        user_id: user.id,
        name: "Done",
        project_id: project.id,
        completed_at: laravel::now()
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Gone",
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 1)
        .equals("groups.0.key", "no-date")
        .has_count("groups.0.tasks", 1)
        .equals("groups.0.tasks.0.name", "Older")
        .equals("groups.0.tasks.0.tags.0.name", "chore")
        .equals("task", json!(null));
    app.get(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 2)
        .equals("groups.0.tasks.0.name", "Newer")
        .equals("groups.0.tasks.0.project.name", "Home")
        .equals("groups.1.key", "completed")
        .equals("groups.1.label", "Completed")
        .equals("groups.1.tasks.0.name", "Done");
    app.get(format!("/tags/{}", chore.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("groups", 1)
        .equals("groups.0.tasks.0.name", "Newer")
        .equals("groups.0.tasks.1.name", "Older");

    Ok(())
}

#[laravel::test]
async fn the_task_address_opens_the_editor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let chore = tag(&user, "chore").await?;
    let task = task(&user, "Water").await?;
    task.tags().attach(&chore).await?;
    let page = format!("/inbox?task={}", task.id);

    app.get(&page)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("task.name", "Water")
        .equals("task.tags.0.id", chore.id);

    app.delete(format!("/tasks/{}", task.id)).acting_as(&user).await;
    app.get(&page)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("task", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_sidebar_and_settings_count_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = project(&user, "Home").await?;
    let chore = tag(&user, "chore").await?;
    let active = task(&user, "Inbox task").await?;
    let completed = create!(Task {
        user_id: user.id,
        name: "Done",
        project_id: project.id,
        completed_at: laravel::now()
    })
    .await?;
    let in_project = create!(Task {
        user_id: user.id,
        name: "Water",
        project_id: project.id
    })
    .await?;
    create!(Task {
        user_id: user.id,
        name: "Gone",
        project_id: project.id,
        deleted_at: laravel::now()
    })
    .await?;
    for task in [&active, &completed, &in_project] {
        task.tags().attach(&chore).await?;
    }

    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sidebar.counts.inbox", 1)
        .equals("sidebar.projects.0.count", 1)
        .equals("sidebar.tags.0.count", 2);
    app.get("/settings/projects")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("projects.0.tasks_count", 2);
    app.get("/settings/tags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tags.0.tasks_count", 3);

    Ok(())
}
