use crate::db::NavigationPreferences;
use serde::Serialize;

#[derive(Default, Serialize)]
pub(super) struct PreferencesResponse {
    pub(super) projects_open: Option<bool>,
    pub(super) tags_open: Option<bool>,
    pub(super) default_view: Option<String>,
    pub(super) built_in_view_order: Option<Vec<String>>,
    pub(super) hidden_built_in_views: Option<Vec<String>>,
}

impl From<NavigationPreferences> for PreferencesResponse {
    fn from(value: NavigationPreferences) -> Self {
        Self {
            projects_open: value.projects_open,
            tags_open: value.tags_open,
            default_view: value.default_view,
            built_in_view_order: split_views(value.built_in_view_order),
            hidden_built_in_views: split_views(value.hidden_built_in_views),
        }
    }
}

fn split_views(value: Option<String>) -> Option<Vec<String>> {
    value.map(|views| {
        views
            .split(',')
            .filter(|view| !view.is_empty())
            .map(String::from)
            .collect()
    })
}
