use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

fn with_admin_env() -> Application {
    app::testing::configure()
        .with_env("ADMIN_EMAIL", " Admin@Example.com ")
        .with_env("ADMIN_PASSWORD", "correct-horse-battery")
        .create()
}

fn with_invalid_admin_email() -> Application {
    app::testing::configure()
        .with_env("ADMIN_EMAIL", "not-an-email")
        .with_env("ADMIN_PASSWORD", "correct-horse-battery")
        .create()
}

#[laravel::test(app = with_admin_env)]
async fn creates_the_first_admin_from_the_environment(app: Application) -> laravel::Result<()> {
    app.command("admin:create")
        .await
        .assert_successful()
        .assert_error_output_contains("Admin `admin@example.com` created.");

    app.assert_database_has("users", json!({ "email": "admin@example.com", "is_admin": true }))
        .await;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse-battery")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test(app = with_admin_env)]
async fn skips_the_admin_when_users_exist(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.command("admin:create").await.assert_successful();

    app.assert_database_count("users", 1).await;
    app.assert_database_missing("users", json!({ "email": "admin@example.com" }))
        .await;

    Ok(())
}

#[laravel::test(app = with_invalid_admin_email)]
async fn rejects_an_invalid_admin_email(app: Application) {
    app.command("admin:create").await.assert_failed();

    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn warns_when_nobody_can_log_in(app: Application) {
    app.command("admin:create")
        .await
        .assert_successful()
        .assert_error_output_contains("No users exist and registration is closed.");
}
