use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{home, navigation_preferences, projects, settings, views};
use crate::routes::auth;

pub fn routes(route: &mut Router) {
    auth::routes(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);

        route.get("/inbox", views::inbox);
        route.get("/today", views::today);
        route.get("/this-week", views::this_week);
        route.get("/next-30-days", views::next_thirty_days);
        route.get("/completed", views::completed);

        route.get("/settings", settings::show);
        route.put(
            "/preferences/navigation/sections",
            navigation_preferences::update_section,
        );
        route.put(
            "/preferences/navigation/default-view",
            navigation_preferences::update_default_view,
        );
        route.put(
            "/preferences/navigation/built-in-views",
            navigation_preferences::update_built_in_views,
        );

        route.get("/projects", projects::index);
        route.post("/projects", projects::store);
        route.put("/projects/{project}", projects::update);
    });

    route.fallback(async || laravel::abort(404));
}
