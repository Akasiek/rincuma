use laravel::auth::Auth;
use laravel::http::{IntoResponse, Next, Redirect, Request, Response, middleware};
use laravel::session::Session;

use crate::http::login_email;
use crate::models::User;

/// Ends the session of a user deactivated, or whose email changed on another device, since logging in.
#[middleware]
pub async fn log_out_stale_sessions(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let is_stale = auth
        .user()
        .await?
        .is_some_and(|user| !user.is_active || login_email::is_outdated(&session, &user));

    if is_stale {
        auth.logout().await?;
        return Ok(Redirect::to("/login").into_response());
    }

    Ok(next.run(request).await)
}
