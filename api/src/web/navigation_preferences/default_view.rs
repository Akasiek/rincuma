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

#[cfg(test)]
mod tests {
    use super::is_valid_default_view;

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
