use app::models::User;
use app::models::project::Project;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_create_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/settings/projects")
        .form([("name", "  Home  "), ("description", "**Plans**"), ("color", "#286983")])
        .await
        .assert_redirect_to("/settings/projects");

    app.assert_database_has(
        "projects",
        json!({ "user_id": user.id, "name": "Home", "description": "**Plans**", "color": "#286983" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_project_flashes_its_id_and_a_toast(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .post("/projects")
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "Home")])
        .follow_redirects()
        .await
        .assert_inertia();

    let created = Project::query()
        .filter(Project::user_id.eq(user.id))
        .first()
        .await?
        .expect("the project is created");
    page.flash("created_id", created.id)
        .flash("toast.title", "Project created")
        .flash("toast.description", "Home");

    Ok(())
}

#[laravel::test]
async fn an_empty_description_and_color_are_saved_as_none(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/settings/projects")
        .form([("name", "Home"), ("description", ""), ("color", "")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "projects",
        json!({ "name": "Home", "description": null, "color": null, "archived_at": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn invalid_names_and_colors_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long_name = "a".repeat(256);
    let rejected = [
        ([("name", ""), ("color", "")], "name"),
        ([("name", long_name.as_str()), ("color", "")], "name"),
        ([("name", "Home"), ("color", "red")], "color"),
        ([("name", "Home"), ("color", "#12345")], "color"),
        ([("name", "Home"), ("color", "#gggggg")], "color"),
    ];

    for (form, field) in rejected {
        app.post("/projects")
            .acting_as(&user)
            .from("/settings/projects")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("projects").await;

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_user_ignoring_case_and_outer_spaces(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/settings/projects")
        .form([("name", " HOME ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post("/projects")
        .acting_as(&other)
        .from("/settings/projects")
        .form([("name", "Home")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("projects", 2).await;

    Ok(())
}

#[laravel::test]
async fn users_update_a_project_and_may_change_the_case_of_its_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "home"
    })
    .await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&user)
        .from("/settings/projects")
        .form([("name", "Home"), ("description", "Chores"), ("color", "#b4637a")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "projects",
        json!({ "id": project.id, "name": "Home", "description": "Chores", "color": "#b4637a" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn renaming_to_a_taken_name_fails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Work"
    })
    .await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&user)
        .from("/settings/projects")
        .form([("name", "home ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_has("projects", json!({ "id": project.id, "name": "Work" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_archive_and_unarchive_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    let path = format!("/projects/{}/archived", project.id);

    app.put(&path)
        .acting_as(&user)
        .from("/settings/projects")
        .form([("archived", "true")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_missing("projects", json!({ "id": project.id, "archived_at": null }))
        .await;

    app.put(&path)
        .acting_as(&user)
        .from("/settings/projects")
        .form([("archived", "false")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("projects", json!({ "id": project.id, "archived_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_delete_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&user)
        .from("/settings/projects")
        .await
        .assert_redirect_to("/settings/projects");

    app.assert_database_empty("projects").await;

    Ok(())
}

#[laravel::test]
async fn users_see_their_project_pages_archived_included(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home",
        archived_at: laravel::now()
    })
    .await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("projects/Show")
        .equals("project.name", "Home");

    Ok(())
}

#[laravel::test]
async fn the_projects_settings_tab_lists_the_users_projects_archived_included(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Work"
    })
    .await?;
    create!(Project {
        user_id: user.id,
        name: "Home",
        archived_at: laravel::now()
    })
    .await?;
    create!(Project {
        user_id: other.id,
        name: "Garden"
    })
    .await?;

    app.get("/settings/projects")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Show")
        .equals("tab", "projects")
        .has_count("projects", 2)
        .equals("projects.0.name", "Home")
        .equals("projects.1.name", "Work");

    Ok(())
}

#[laravel::test]
async fn other_users_projects_are_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: owner.id,
        name: "Home"
    })
    .await?;
    let path = format!("/projects/{}", project.id);

    app.get(&path).acting_as(&user).await.assert_not_found();
    app.put(&path)
        .acting_as(&user)
        .form([("name", "Mine")])
        .await
        .assert_not_found();
    app.put(format!("{path}/archived"))
        .acting_as(&user)
        .form([("archived", "true")])
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&user).await.assert_not_found();

    app.assert_database_has(
        "projects",
        json!({ "id": project.id, "name": "Home", "archived_at": null }),
    )
    .await;

    Ok(())
}
