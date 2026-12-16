use laravel::prelude::*;

use crate::models::User;
use crate::models::navigation_preference::NavigationPreference;

/// Sends the user to their default view.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let preferences = NavigationPreference::of(user.id).await?;

    let path = NavigationPreference::default_view_path(preferences.as_ref()).await?;

    Ok(Redirect::to(path))
}
