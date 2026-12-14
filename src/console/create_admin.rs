use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::db;
use laravel::hash::Password;
use laravel::model::create;
use laravel::validation::Validate;

use crate::config::accounts::Accounts;
use crate::models::User;

#[derive(Validate)]
struct NewAdmin {
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, password)]
    password: Password,
}

/// Create the first admin from ADMIN_EMAIL and ADMIN_PASSWORD while there are no users.
#[command("admin:create")]
pub async fn create_admin(accounts: Section<Accounts>, console: &mut Console) -> laravel::Result<()> {
    // Compose passes unset variables as empty strings.
    let email = accounts.admin_email.as_deref().filter(|email| !email.trim().is_empty());
    let password = accounts
        .admin_password
        .as_deref()
        .filter(|password| !password.is_empty());

    let Some((email, password)) = email.zip(password) else {
        warn_if_nobody_can_log_in(&accounts, console).await?;
        return Ok(());
    };

    let admin = NewAdmin {
        email: email.trim().to_lowercase(),
        password: password.into(),
    };

    let created = db::transaction(async |_| create_if_no_users(&admin).await).await?;

    if created {
        console.success(format!("Admin `{}` created.", admin.email));
    } else {
        console.info("Users already exist, skipping the admin from ADMIN_EMAIL.");
    }

    Ok(())
}

async fn create_if_no_users(admin: &NewAdmin) -> laravel::Result<bool> {
    User::lock_table().await?;

    if User::query().exists().await? {
        return Ok(false);
    }

    admin.validate().await?;
    create!(User {
        email: &admin.email,
        password: &admin.password,
        is_admin: true,
    })
    .await?;

    Ok(true)
}

async fn warn_if_nobody_can_log_in(accounts: &Accounts, console: &mut Console) -> laravel::Result<()> {
    let has_users = User::query().exists().await?;

    if !has_users && !accounts.registration_enabled {
        console.warn("No users exist and registration is closed. Set ADMIN_EMAIL and ADMIN_PASSWORD, or REGISTRATION_ENABLED=true.");
    }

    Ok(())
}
