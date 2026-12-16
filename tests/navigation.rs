use app::models::User;
use app::models::navigation_preference::NavigationPreference;
use app::models::project::Project;
use app::models::tag::Tag;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

const VIEWS: [&str; 5] = ["inbox", "today", "next-seven-days", "next-thirty-days", "completed"];

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/inbox").await.assert_redirect_to("/login");
    app.get("/settings").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_land_on_the_inbox_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/inbox");

    Ok(())
}

#[laravel::test]
async fn users_land_on_their_default_view(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(NavigationPreference {
        user_id: user.id,
        default_view: Some("next-seven-days".to_owned()),
    })
    .await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/this-week");

    Ok(())
}

#[laravel::test]
async fn users_land_on_a_project_or_tag_default_view(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let project = create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    let tag = create!(Tag {
        user_id: user.id,
        name: "chore"
    })
    .await?;
    let mut preference = create!(NavigationPreference {
        user_id: user.id,
        default_view: Some(format!("project:{}", project.id)),
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    update!(preference {
        default_view: Some(format!("tag:{}", tag.id))
    })
    .await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/tags/{}", tag.id));

    Ok(())
}

#[laravel::test]
async fn missing_foreign_or_archived_default_views_fall_back_to_the_inbox(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let archived = create!(Project {
        user_id: user.id,
        name: "Home",
        archived_at: laravel::now()
    })
    .await?;
    let foreign = create!(Tag {
        user_id: other.id,
        name: "chore"
    })
    .await?;
    let mut preference = create!(NavigationPreference {
        user_id: user.id,
        default_view: Some("project:999999".to_owned()),
    })
    .await?;

    for view in [
        format!("project:{}", archived.id),
        format!("tag:{}", foreign.id),
        "project:999999".to_owned(),
    ] {
        update!(preference {
            default_view: Some(view)
        })
        .await?;

        app.get("/").acting_as(&user).await.assert_redirect_to("/inbox");
    }

    Ok(())
}

#[laravel::test]
async fn users_see_the_built_in_views_and_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pages = [
        ("/inbox", "inbox"),
        ("/today", "today"),
        ("/this-week", "next-seven-days"),
        ("/next-30-days", "next-thirty-days"),
        ("/completed", "completed"),
    ];

    for (path, view) in pages {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component("views/Show")
            .equals("view", view);
    }

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Show")
        .equals("tab", "navigation");

    Ok(())
}

#[laravel::test]
async fn the_sidebar_gets_the_users_preferences_open_projects_and_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Project {
        user_id: user.id,
        name: "Work"
    })
    .await?;
    create!(Project {
        user_id: user.id,
        name: "Home"
    })
    .await?;
    create!(Project {
        user_id: other.id,
        name: "Garden"
    })
    .await?;
    create!(Project {
        user_id: user.id,
        name: "Archive",
        archived_at: laravel::now()
    })
    .await?;
    create!(Tag {
        user_id: user.id,
        name: "chore",
        color: "#56949f"
    })
    .await?;

    app.put("/preferences/navigation/built-in-views")
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "order": ["today", "inbox", "next-seven-days", "next-thirty-days", "completed"], "hidden": ["completed"] }))
        // Like the Inertia router, which asks for HTML.
        .header("accept", "text/html, application/xhtml+xml")
        .await;
    app.put("/preferences/navigation/sections")
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "section": "projects", "open": false }))
        // Like the Inertia router, which asks for HTML.
        .header("accept", "text/html, application/xhtml+xml")
        .await;

    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("navigation.projects_open", false)
        .equals("navigation.tags_open", json!(null))
        .equals("navigation.default_view", json!(null))
        .equals(
            "navigation.built_in_view_order",
            json!(["today", "inbox", "next-seven-days", "next-thirty-days", "completed"]),
        )
        .equals("navigation.hidden_built_in_views", json!(["completed"]))
        .has_count("navigation.projects", 2)
        .equals("navigation.projects.0.name", "Home")
        .equals("navigation.projects.1.name", "Work")
        .has_count("navigation.tags", 1)
        .equals("navigation.tags.0.name", "chore")
        .equals("navigation.tags.0.color", "#56949f");

    Ok(())
}

#[laravel::test]
async fn users_save_their_default_view(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for view in ["completed", "project:12", "tag:3"] {
        app.put("/preferences/navigation/default-view")
            .acting_as(&user)
            .from("/settings")
            .header("x-inertia", "true")
            .json(json!({ "view": view }))
            // Like the Inertia router, which asks for HTML.
            .header("accept", "text/html, application/xhtml+xml")
            .await
            .assert_redirect_back_without_errors();

        app.assert_database_has(
            "navigation_preferences",
            json!({ "user_id": user.id, "default_view": view }),
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn unknown_default_views_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for view in ["", "all", "project:", "project:0", "tag:-1", "tag:x", "label:3"] {
        app.put("/preferences/navigation/default-view")
            .acting_as(&user)
            .from("/settings")
            .header("x-inertia", "true")
            .json(json!({ "view": view }))
            // Like the Inertia router, which asks for HTML.
            .header("accept", "text/html, application/xhtml+xml")
            .await
            .assert_redirect_back_with_errors(&["view"]);
    }

    app.assert_database_empty("navigation_preferences").await;

    Ok(())
}

#[laravel::test]
async fn users_save_the_order_and_visibility_of_built_in_views(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = ["completed", "today", "inbox", "next-thirty-days", "next-seven-days"];

    for hidden in [vec!["inbox", "completed"], VIEWS.to_vec(), vec![]] {
        app.put("/preferences/navigation/built-in-views")
            .acting_as(&user)
            .from("/settings")
            .header("x-inertia", "true")
            .json(json!({ "order": order, "hidden": hidden }))
            // Like the Inertia router, which asks for HTML.
            .header("accept", "text/html, application/xhtml+xml")
            .await
            .assert_redirect_back_without_errors();
    }

    app.assert_database_count("navigation_preferences", 1).await;

    Ok(())
}

#[laravel::test]
async fn incomplete_duplicated_or_unknown_built_in_views_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rejected = [
        json!({ "order": ["inbox", "today", "next-seven-days", "next-thirty-days"], "hidden": [] }),
        json!({ "order": ["inbox", "inbox", "next-seven-days", "next-thirty-days", "completed"], "hidden": [] }),
        json!({ "order": ["inbox", "today", "next-seven-days", "next-thirty-days", "all"], "hidden": [] }),
        json!({ "order": VIEWS, "hidden": ["all"] }),
        json!({ "order": VIEWS, "hidden": ["today", "today"] }),
    ];

    for body in rejected {
        app.put("/preferences/navigation/built-in-views")
            .acting_as(&user)
            .from("/settings")
            .header("x-inertia", "true")
            .json(body)
            // Like the Inertia router, which asks for HTML.
            .header("accept", "text/html, application/xhtml+xml")
            .await
            .assert_redirect_back();
    }

    app.assert_database_empty("navigation_preferences").await;

    Ok(())
}

#[laravel::test]
async fn unknown_sections_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/preferences/navigation/sections")
        .acting_as(&user)
        .from("/inbox")
        .header("x-inertia", "true")
        .json(json!({ "section": "views", "open": true }))
        // Like the Inertia router, which asks for HTML.
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_back_with_errors(&["section"]);

    app.assert_database_empty("navigation_preferences").await;

    Ok(())
}
