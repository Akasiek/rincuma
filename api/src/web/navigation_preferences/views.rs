use std::collections::HashSet;

const BUILT_IN_VIEWS: [&str; 5] = [
    "inbox",
    "today",
    "next-seven-days",
    "next-thirty-days",
    "completed",
];

/// Accepts a Built-in view name, `project:<id>`, or `tag:<id>`.
///
/// Project and tag ownership is not checked: the web app falls back to Inbox
/// when the referenced View does not exist for the user.
pub(super) fn is_valid_default_view(value: &str) -> bool {
    if BUILT_IN_VIEWS.contains(&value) {
        return true;
    }

    match value.split_once(':') {
        Some(("project" | "tag", id)) => id.parse::<i64>().is_ok_and(|id| id > 0),
        _ => false,
    }
}

/// Accepts every Built-in view exactly once in `order`, and only distinct Built-in views in `hidden`.
pub(super) fn is_valid_built_in_views(order: &[String], hidden: &[String]) -> bool {
    let has_every_view_once = order.len() == BUILT_IN_VIEWS.len()
        && BUILT_IN_VIEWS
            .iter()
            .all(|view| order.iter().any(|item| item == view));
    let has_known_hidden = hidden
        .iter()
        .all(|view| BUILT_IN_VIEWS.contains(&view.as_str()));
    let has_distinct_hidden = hidden.iter().collect::<HashSet<_>>().len() == hidden.len();

    has_every_view_once && has_known_hidden && has_distinct_hidden
}

#[cfg(test)]
mod tests {
    use super::{is_valid_built_in_views, is_valid_default_view};

    fn views(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn accepts_reordered_built_in_views_with_hidden_ones() {
        let order = views(&[
            "completed",
            "today",
            "inbox",
            "next-thirty-days",
            "next-seven-days",
        ]);

        assert!(is_valid_built_in_views(
            &order,
            &views(&["inbox", "completed"])
        ));
        assert!(is_valid_built_in_views(&order, &order));
    }

    #[test]
    fn rejects_incomplete_duplicated_or_unknown_built_in_views() {
        let full = views(&[
            "inbox",
            "today",
            "next-seven-days",
            "next-thirty-days",
            "completed",
        ]);
        let missing = views(&["inbox", "today", "next-seven-days", "next-thirty-days"]);
        let duplicated = views(&[
            "inbox",
            "inbox",
            "next-seven-days",
            "next-thirty-days",
            "completed",
        ]);

        assert!(!is_valid_built_in_views(&missing, &[]));
        assert!(!is_valid_built_in_views(&duplicated, &[]));
        assert!(!is_valid_built_in_views(&full, &views(&["all"])));
        assert!(!is_valid_built_in_views(&full, &views(&["today", "today"])));
    }

    #[test]
    fn accepts_built_in_project_and_tag_views() {
        for value in ["inbox", "completed", "project:1", "tag:42"] {
            assert!(is_valid_default_view(value), "{value}");
        }
    }

    #[test]
    fn rejects_unknown_or_malformed_views() {
        for value in [
            "",
            "all",
            "project:",
            "project:0",
            "tag:-1",
            "tag:x",
            "label:3",
        ] {
            assert!(!is_valid_default_view(value), "{value}");
        }
    }
}
