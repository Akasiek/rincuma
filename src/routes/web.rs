use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{
    daily_reminders, home, navigation_preferences, notification_settings, notification_tests, projects, settings, tags,
    tasks, views,
};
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

        route.get("/settings", settings::navigation);
        route.get("/settings/projects", settings::projects);
        route.get("/settings/tags", settings::tags);
        route.get("/settings/notifications", settings::notifications);
        route.put("/settings/notifications", notification_settings::update);
        route.post("/settings/notifications/enabled", notification_settings::enable);
        route.delete("/settings/notifications/enabled", notification_settings::disable);
        route.put("/settings/notifications/daily-reminder", daily_reminders::update);
        route.delete("/settings/notifications/daily-reminder", daily_reminders::destroy);
        route.post("/settings/notifications/test", notification_tests::store);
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

        route.post("/projects", projects::store);
        route.get("/projects/{project}", projects::show);
        route.put("/projects/{project}", projects::update);
        route.delete("/projects/{project}", projects::destroy);
        route.put("/projects/{project}/archived", projects::update_archived);

        route.post("/tags", tags::store);
        route.get("/tags/{tag}", tags::show);
        route.put("/tags/{tag}", tags::update);
        route.delete("/tags/{tag}", tags::destroy);

        route.post("/tasks", tasks::store);
        route.put("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);
        route.put("/tasks/{task}/description", tasks::update_description);
        route.post("/tasks/{task}/complete", tasks::complete);
        route.delete("/tasks/{task}/complete", tasks::reopen);
        route.post("/tasks/{task}/restore", tasks::restore);
    });

    route.fallback(async || laravel::abort(404));
}
