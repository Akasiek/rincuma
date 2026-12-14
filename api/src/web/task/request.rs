use std::collections::HashSet;

use garde::Validate;
use jiff::Timestamp;
use serde::Deserialize;

use super::recurrence::RecurrenceChange;
use crate::db::TaskPriority;

#[derive(Deserialize, Validate)]
#[garde(allow_unvalidated)]
pub(super) struct SaveTaskRequest {
    #[garde(length(bytes, min = 1, max = 255))]
    pub(super) name: String,
    pub(super) description: Option<String>,
    pub(super) due_at: Option<Timestamp>,
    pub(super) due_on: Option<jiff::civil::Date>,
    pub(super) priority: Option<TaskPriority>,
    pub(super) project_id: Option<i64>,
    pub(super) parent_id: Option<i64>,
    #[serde(default)]
    #[garde(custom(validate_tag_ids))]
    pub(super) tag_ids: Vec<i64>,
    /// Missing preserves the rule; null disables it; an object replaces it.
    #[serde(default)]
    pub(super) recurrence: RecurrenceChange,
}

impl SaveTaskRequest {
    /// A Task is due either at a moment or on a date-only Due date, never both.
    pub(super) fn has_conflicting_due(&self) -> bool {
        self.due_at.is_some() && self.due_on.is_some()
    }
}

fn validate_tag_ids(tag_ids: &[i64], _: &()) -> garde::Result {
    let mut seen = HashSet::new();
    if tag_ids.iter().any(|&id| id <= 0 || !seen.insert(id)) {
        Err(garde::Error::new("tag IDs must be positive and unique"))
    } else {
        Ok(())
    }
}
