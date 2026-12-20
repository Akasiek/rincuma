use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

/// Logs in on a new device. Pass the response to `with_cookies_from` to act from that device.
async fn log_in(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", password)])
        .await
}

async fn assert_logged_in(app: &Application, device: &TestResponse) {
    app.get("/inbox").with_cookies_from(device).await.assert_ok();
}

async fn assert_logged_out(app: &Application, device: &TestResponse) {
    app.get("/inbox")
        .with_cookies_from(device)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

fn password_form<'a>(current: &'a str, new: &'a str, confirmation: &'a str) -> [(&'a str, &'a str); 3] {
    [
        ("current_password", current),
        ("password", new),
        ("password_confirmation", confirmation),
    ]
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/profile/edit").await.assert_redirect_to("/login");
    app.put("/profile/email")
        .form([("email", "kamil@example.com")])
        .await
        .assert_redirect_to("/login");
    app.put("/profile/password")
        .form(password_form("password", "new-password-1", "new-password-1"))
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_see_the_profile_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/profile/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("profile/Edit")
        .equals("auth.user.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn email_change_is_normalized_and_logs_out_only_other_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let laptop = log_in(&app, &user.email, "password").await;
    let phone = log_in(&app, &user.email, "password").await;

    app.put("/profile/email")
        .with_cookies_from(&laptop)
        .from("/profile/edit")
        .form([("email", " New@Example.com ")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_inertia()
        .flash("toast.title", "Email updated")
        .equals("auth.user.email", "new@example.com");

    app.assert_database_has("users", json!({ "id": user.id, "email": "new@example.com" }))
        .await;
    assert_logged_in(&app, &laptop).await;
    assert_logged_out(&app, &phone).await;

    Ok(())
}

#[laravel::test]
async fn rejected_email_change_keeps_profile_and_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(User::factory() { email: "taken@example.com" }).await?;
    let laptop = log_in(&app, &user.email, "password").await;
    let phone = log_in(&app, &user.email, "password").await;

    for email in ["TAKEN@example.com", "not-an-email", ""] {
        app.put("/profile/email")
            .with_cookies_from(&laptop)
            .from("/profile/edit")
            .form([("email", email)])
            .await
            .assert_redirect_back()
            .assert_invalid_in("update_email", &["email"]);
    }

    app.assert_database_has("users", json!({ "id": user.id, "email": user.email }))
        .await;
    assert_logged_in(&app, &phone).await;

    Ok(())
}

#[laravel::test]
async fn password_change_checks_current_password_and_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let laptop = log_in(&app, &user.email, "password").await;
    let phone = log_in(&app, &user.email, "password").await;

    let rejected = [
        (
            password_form("wrong-password", "new-password-1", "new-password-1"),
            "current_password",
        ),
        (
            password_form("password", "new-password-1", "other-password-1"),
            "password",
        ),
    ];

    for (form, field) in rejected {
        app.put("/profile/password")
            .with_cookies_from(&laptop)
            .from("/profile/edit")
            .form(form)
            .await
            .assert_redirect_back()
            .assert_invalid_in("update_password", &[field]);
    }

    assert_logged_in(&app, &phone).await;
    log_in(&app, &user.email, "password")
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn password_change_logs_out_only_other_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let laptop = log_in(&app, &user.email, "password").await;
    let phone = log_in(&app, &user.email, "password").await;

    let saved = app
        .put("/profile/password")
        .with_cookies_from(&laptop)
        .from("/profile/edit")
        .form(password_form("password", "new-password-1", "new-password-1"))
        .follow_redirects()
        .await;

    saved
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_inertia()
        .flash("toast.title", "Password updated");

    assert_logged_in(&app, &saved).await;
    assert_logged_out(&app, &phone).await;
    log_in(&app, &user.email, "new-password-1")
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
