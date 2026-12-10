//! Checklist items stored as GitHub-flavored Markdown task list lines (`- [x] item`).

const LIST_MARKERS: [char; 3] = ['-', '*', '+'];
const FENCES: [&str; 2] = ["```", "~~~"];

/// Returns the description with every checked checklist item unchecked,
/// so a recurring occurrence starts with a fresh checklist.
pub(super) fn uncheck_checklist(markdown: &str) -> String {
    let mut in_fence = false;

    markdown
        .split_inclusive('\n')
        .map(|line| {
            let content = line.trim_start();
            if FENCES.iter().any(|fence| content.starts_with(fence)) {
                in_fence = !in_fence;
                return line.to_owned();
            }
            if in_fence {
                return line.to_owned();
            }
            uncheck_line(line)
        })
        .collect()
}

fn uncheck_line(line: &str) -> String {
    let content = line.trim_start();
    let prefix = line.strip_suffix(content).unwrap_or_default();

    let Some(marker) = content
        .chars()
        .next()
        .filter(|marker| LIST_MARKERS.contains(marker))
    else {
        return line.to_owned();
    };
    let rest = content.get(marker.len_utf8()..).unwrap_or_default();
    let Some(after) = rest
        .strip_prefix(" [x]")
        .or_else(|| rest.strip_prefix(" [X]"))
    else {
        return line.to_owned();
    };
    let ends_marker = after.is_empty() || after.starts_with([' ', '\n', '\r']);

    if ends_marker {
        format!("{prefix}{marker} [ ]{after}")
    } else {
        line.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::uncheck_checklist;

    #[test]
    fn unchecks_checked_items_and_keeps_the_rest() {
        let markdown = "Shopping:\n\n- [x] Milk\n- [ ] Bread\n  * [X] Nested\n- Plain item\n";

        assert_eq!(
            uncheck_checklist(markdown),
            "Shopping:\n\n- [ ] Milk\n- [ ] Bread\n  * [ ] Nested\n- Plain item\n"
        );
    }

    #[test]
    fn leaves_code_blocks_and_lookalikes_untouched() {
        let markdown = "```\n- [x] In code\n```\n- [x]Not an item\nText - [x] inline\n- [x]";

        assert_eq!(
            uncheck_checklist(markdown),
            "```\n- [x] In code\n```\n- [x]Not an item\nText - [x] inline\n- [ ]"
        );
    }
}
