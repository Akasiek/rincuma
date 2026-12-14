use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{projects, welcome};
use crate::routes::auth;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    auth::routes(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/projects", projects::index);
        route.post("/projects", projects::store);
        route.put("/projects/{project}", projects::update);
    });

    route.fallback(async || laravel::abort(404));
}
