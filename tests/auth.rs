use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn registration_open() -> Application {
    app::testing::configure()
        .with_env("REGISTRATION_ENABLED", "true")
        .create()
}

fn register_form(email: &str) -> [(&str, &str); 3] {
    [
        ("email", email),
        ("password", "correct-horse-battery"),
        ("password_confirmation", "correct-horse-battery"),
    ]
}

#[laravel::test]
async fn guests_see_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("registration_enabled", false);
}

#[laravel::test]
async fn registration_is_closed_by_default(app: Application) -> laravel::Result<()> {
    app.get("/register").await.assert_not_found();
    app.post("/register")
        .form(register_form("kamil@example.com"))
        .await
        .assert_not_found();

    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test(app = registration_open)]
async fn the_first_registered_user_becomes_an_admin(app: Application) -> laravel::Result<()> {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");

    app.post("/register")
        .form(register_form("Kamil@Example.com"))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "email": "kamil@example.com", "is_admin": true }))
        .await;

    Ok(())
}

#[laravel::test(app = registration_open)]
async fn later_registered_users_are_not_admins(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.post("/register")
        .form(register_form("kamil@example.com"))
        .await
        .assert_redirect_to("/");

    app.assert_database_has("users", json!({ "email": "kamil@example.com", "is_admin": false }))
        .await;

    Ok(())
}

#[laravel::test(app = registration_open)]
async fn registration_rejects_a_taken_email_in_any_case(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "kamil@example.com" }).await?;

    app.post("/register")
        .from("/register")
        .form(register_form("KAMIL@example.com"))
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "kamil@example.com", password: "password" }).await?;

    app.post("/login")
        .form([("email", "Kamil@Example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["credentials"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn inactive_users_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().inactive().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["credentials"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_rate_limited_after_five_failures(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["credentials"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn deactivated_users_are_logged_out_on_their_next_request(app: Application) -> laravel::Result<()> {
    let user = User::factory().inactive().create().await?;

    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
