use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_home_page(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Home");
}

#[laravel::test]
async fn users_see_the_home_page_too(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page_from_projects(app: Application) {
    app.get("/projects").await.assert_redirect_to("/login");
}
