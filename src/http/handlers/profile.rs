use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::login_email;
use crate::models::User;

#[laravel::input]
#[validate(authenticated, form = "update_email")]
pub struct UpdateEmail {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated, form = "update_password")]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("profile/Edit", ())
}

pub async fn update_email(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<UpdateEmail>,
) -> laravel::Result<Redirect> {
    update!(user { email: &form.email }).await?;
    login_email::remember(&session, &user);
    inertia::flash("toast", "Email updated.")?;

    Ok(Redirect::back())
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    inertia::flash("toast", "Password updated.")?;

    Ok(Redirect::back())
}
