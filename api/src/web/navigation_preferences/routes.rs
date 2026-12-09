use super::handlers::{get_preferences, save_built_in_views, save_default_view, save_section};
use crate::app_state::AppState;
use axum::{
    Router,
    routing::{get, put},
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/preferences/navigation", get(get_preferences))
        .route(
            "/preferences/navigation/default-view",
            put(save_default_view),
        )
        .route(
            "/preferences/navigation/built-in-views",
            put(save_built_in_views),
        )
        .route("/preferences/navigation/{section}", put(save_section))
}
