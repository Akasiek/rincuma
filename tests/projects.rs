use app::models::User;
use app::models::project::Project;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_see_only_their_own_projects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    create!(Project {
        user_id: other.id,
        name: "Work"
    })
    .await?;

    app.get("/projects")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("projects/Index")
        .has_count("projects", 1)
        .first("projects", |project| project.equals("name", "Home").etc());

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form([("name", "  Home  ")])
        .await
        .assert_redirect_to("/projects");

    app.assert_database_has("projects", json!({ "user_id": user.id, "name": "Home" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn project_names_are_unique_per_user_regardless_of_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/projects")
        .form([("name", "HOME")])
        .await
        .assert_redirect_back()
        .assert_invalid_in("create_project", &["name"]);

    Ok(())
}

#[laravel::test]
async fn other_users_may_use_the_same_name(app: Application) -> laravel::Result<()> {
    let other = User::factory().create().await?;
    create!(Project {
        user_id: other.id,
        name: "Home"
    })
    .await?;
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form([("name", "Home")])
        .await
        .assert_redirect_to("/projects");

    Ok(())
}

#[laravel::test]
async fn users_can_rename_a_project_and_change_its_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "home"
    })
    .await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&user)
        .form([("name", "Home")])
        .await
        .assert_redirect_to("/projects");

    app.assert_database_has("projects", json!({ "id": project.id, "name": "Home" }))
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
        .from("/projects")
        .form([("name", "home")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn users_cannot_rename_someone_elses_project(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let project = create!(Project {
        user_id: owner.id,
        name: "Home"
    })
    .await?;
    let user = User::factory().create().await?;

    app.put(format!("/projects/{}", project.id))
        .acting_as(&user)
        .form([("name", "Mine")])
        .await
        .assert_forbidden();

    Ok(())
}
