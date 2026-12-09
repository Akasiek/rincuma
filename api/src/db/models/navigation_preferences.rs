use super::user::User;
use toasty::{Deferred, Model};

#[derive(Model)]
pub(crate) struct NavigationPreferences {
    #[key]
    pub(crate) owner_id: i64,
    #[belongs_to(key = owner_id, references = id)]
    pub(crate) owner: Deferred<User>,
    pub(crate) projects_open: Option<bool>,
    pub(crate) tags_open: Option<bool>,
    pub(crate) default_view: Option<String>,
    /// Comma-separated Built-in views in navigation order.
    pub(crate) built_in_view_order: Option<String>,
    /// Comma-separated Built-in views hidden from the navigation.
    pub(crate) hidden_built_in_views: Option<String>,
}
