use laravel::inertia;
use serde::Serialize;

/// A two-line toast, like "Project created" over the project's name.
#[derive(Serialize)]
struct Toast<'a> {
    title: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'a str>,
}

/// Shows a toast with only a title, for changes that need no subject.
pub fn flash(title: &str) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        Toast {
            title,
            description: None,
        },
    )
}

/// Shows a toast whose second line names what changed.
pub fn flash_about(title: &str, subject: &str) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        Toast {
            title,
            description: Some(subject),
        },
    )
}
