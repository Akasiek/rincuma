use laravel::auth::Auth;
use laravel::config::Section;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::config::accounts::Accounts;
use crate::http::handlers::welcome;
use crate::http::login_email;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create(accounts: Section<Accounts>) -> laravel::Result<Page> {
    laravel::abort_unless(accounts.registration_enabled, 404)?;

    Ok(inertia::render("auth/Register", ()))
}

pub async fn store(
    accounts: Section<Accounts>,
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(accounts.registration_enabled, 404)?;

    let user = db::transaction(async |_| {
        User::lock_table().await?;
        let is_first = !User::query().exists().await?;

        create!(User {
            email: &form.email,
            password: &form.password,
            is_admin: is_first,
        })
        .await
    })
    .await?;

    auth.login(&user).await?;
    login_email::remember(&session, &user);

    Ok(redirect!(welcome::show))
}
