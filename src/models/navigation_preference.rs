use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::project::Project;
use crate::models::tag::Tag;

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

    /// How many days from today the view lists, for the views that list tasks by due date.
    pub fn due_days(self) -> Option<i64> {
        match self {
            Self::Today => Some(1),
            Self::NextSevenDays => Some(7),
            Self::NextThirtyDays => Some(30),
            Self::Inbox | Self::Completed => None,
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

    /// The path of the default view, or Inbox when that view no longer exists or is archived.
    pub async fn default_view_path(preferences: Option<&Self>) -> laravel::Result<String> {
        let inbox = BuiltInView::Inbox.path().to_owned();
        let Some(preferences) = preferences else {
            return Ok(inbox);
        };
        let view = preferences.default_view.as_deref().unwrap_or_default();
        let path = match view.split_once(':') {
            Some(("project", id)) => project_path(preferences.user_id, id).await?,
            Some(("tag", id)) => tag_path(preferences.user_id, id).await?,
            _ => built_in_path(view),
        };

        Ok(path.unwrap_or(inbox))
    }
}

fn built_in_path(view: &str) -> Option<String> {
    let built_in = serde_json::from_value::<BuiltInView>(json!(view)).ok();

    built_in.map(|view| view.path().to_owned())
}

async fn project_path(user_id: u64, id: &str) -> laravel::Result<Option<String>> {
    let Ok(id) = id.parse() else {
        return Ok(None);
    };
    let path = format!("/projects/{id}");

    Ok(Project::is_open(user_id, id).await?.then_some(path))
}

async fn tag_path(user_id: u64, id: &str) -> laravel::Result<Option<String>> {
    let Ok(id) = id.parse() else {
        return Ok(None);
    };
    let path = format!("/tags/{id}");

    Ok(Tag::is_owned(user_id, id).await?.then_some(path))
}
