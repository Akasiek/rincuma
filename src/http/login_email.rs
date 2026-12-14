use laravel::session::Session;

use crate::models::User;

/// The email a session logged in with. Changing the email logs out sessions that still hold the old
/// one, with any session driver, the way a password change does in the framework.
const KEY: &str = "login_email";

pub fn remember(session: &Session, user: &User) {
    session.put(KEY, &user.email);
}

/// A session without the key, like one from `acting_as` in tests, is not outdated.
pub fn is_outdated(session: &Session, user: &User) -> bool {
    session.get::<String>(KEY).is_some_and(|email| email != user.email)
}
