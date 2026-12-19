use app::models::User;
use app::models::tag::Tag;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_create_a_tag(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tags")
        .acting_as(&user)
        .from("/settings/tags")
        .form([("name", "  chore  "), ("color", "#56949f")])
        .await
        .assert_redirect_to("/settings/tags");

    app.assert_database_has(
        "tags",
        json!({ "user_id": user.id, "name": "chore", "color": "#56949f" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_tag_flashes_its_id(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .post("/tags")
        .acting_as(&user)
        .from("/inbox")
        .form([("name", "chore")])
        .follow_redirects()
        .await
        .assert_inertia();

    let created = Tag::query()
        .filter(Tag::user_id.eq(user.id))
        .first()
        .await?
        .expect("the tag is created");
    page.flash("created_id", created.id);

    Ok(())
}

#[laravel::test]
async fn invalid_names_and_colors_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rejected = [
        ([("name", ""), ("color", "")], "name"),
        ([("name", "chore"), ("color", "#1234567")], "color"),
    ];

    for (form, field) in rejected {
        app.post("/tags")
            .acting_as(&user)
            .from("/settings/tags")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.assert_database_empty("tags").await;

    Ok(())
}

#[laravel::test]
async fn names_are_unique_per_user_ignoring_case_and_outer_spaces(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Tag {
        user_id: user.id,
        name: "chore"
    })
    .await?;
    let errand = create!(Tag {
        user_id: user.id,
        name: "errand"
    })
    .await?;

    app.post("/tags")
        .acting_as(&user)
        .from("/settings/tags")
        .form([("name", " CHORE ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.put(format!("/tags/{}", errand.id))
        .acting_as(&user)
        .from("/settings/tags")
        .form([("name", "Chore")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post("/tags")
        .acting_as(&other)
        .from("/settings/tags")
        .form([("name", "chore")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("tags", 3).await;

    Ok(())
}

#[laravel::test]
async fn users_update_a_tag(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag {
        user_id: user.id,
        name: "chore",
        color: "#56949f"
    })
    .await?;

    app.put(format!("/tags/{}", tag.id))
        .acting_as(&user)
        .from("/settings/tags")
        .form([("name", "Chore"), ("color", "")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("tags", json!({ "id": tag.id, "name": "Chore", "color": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_delete_a_tag(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag {
        user_id: user.id,
        name: "chore"
    })
    .await?;

    app.delete(format!("/tags/{}", tag.id))
        .acting_as(&user)
        .from("/settings/tags")
        .await
        .assert_redirect_to("/settings/tags");

    app.assert_database_empty("tags").await;

    Ok(())
}

#[laravel::test]
async fn users_see_their_tag_pages_and_settings_tab(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let tag = create!(Tag {
        user_id: user.id,
        name: "chore"
    })
    .await?;
    create!(Tag {
        user_id: other.id,
        name: "errand"
    })
    .await?;

    app.get(format!("/tags/{}", tag.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tags/Show")
        .equals("tag.name", "chore");
    app.get("/settings/tags")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Show")
        .equals("tab", "tags")
        .has_count("tags", 1)
        .equals("tags.0.name", "chore");

    Ok(())
}

#[laravel::test]
async fn other_users_tags_are_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let user = User::factory().create().await?;
    let tag = create!(Tag {
        user_id: owner.id,
        name: "chore"
    })
    .await?;
    let path = format!("/tags/{}", tag.id);

    app.get(&path).acting_as(&user).await.assert_not_found();
    app.put(&path)
        .acting_as(&user)
        .form([("name", "mine")])
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&user).await.assert_not_found();

    app.assert_database_has("tags", json!({ "id": tag.id, "name": "chore" }))
        .await;

    Ok(())
}
