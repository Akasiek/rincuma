use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The built-in views, in their default order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "kebab-case")]
pub enum BuiltInView {
    Inbox,
    Today,
    NextSevenDays,
    NextThirtyDays,
    Completed,
}

impl BuiltInView {
    pub fn path(self) -> &'static str {
        match self {
            Self::Inbox => "/inbox",
            Self::Today => "/today",
            Self::NextSevenDays => "/this-week",
            Self::NextThirtyDays => "/next-30-days",
            Self::Completed => "/completed",
        }
    }
}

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
    pub built_in_view_order: Option<Json<Vec<BuiltInView>>>,
    pub hidden_built_in_views: Option<Json<Vec<BuiltInView>>>,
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
        let built_in = view.and_then(|view| serde_json::from_value::<BuiltInView>(json!(view)).ok());

        built_in.unwrap_or(BuiltInView::Inbox).path()
    }
}
