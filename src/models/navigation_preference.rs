use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

/// Built-in views and their paths, in their default order.
pub const BUILT_IN_VIEWS: [(&str, &str); 5] = [
    ("inbox", "/inbox"),
    ("today", "/today"),
    ("next-seven-days", "/this-week"),
    ("next-thirty-days", "/next-30-days"),
    ("completed", "/completed"),
];

/// How a user's navigation looks. Every setting is `None` until the user changes it.
/// Only the settings are serialized, since the sidebar needs nothing else.
#[model(table = "navigation_preferences")]
pub struct NavigationPreference {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub projects_open: Option<bool>,
    pub tags_open: Option<bool>,
    pub default_view: Option<String>,
    pub built_in_view_order: Option<Json<Vec<String>>>,
    pub hidden_built_in_views: Option<Json<Vec<String>>>,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

impl NavigationPreference {
    pub async fn of(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::user_id.eq(user_id)).first().await
    }

    /// The path of the default view. Project and tag views fall back to Inbox until #16 adds their pages.
    pub fn default_view_path(preferences: Option<&Self>) -> &'static str {
        let view = preferences.and_then(|preferences| preferences.default_view.as_deref());
        let built_in = BUILT_IN_VIEWS.iter().find(|(name, _)| Some(*name) == view);

        built_in.map_or(BUILT_IN_VIEWS[0].1, |(_, path)| path)
    }
}
