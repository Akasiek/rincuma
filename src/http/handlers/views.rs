use laravel::inertia::{self, Page, props};

pub async fn inbox() -> Page {
    render("inbox")
}

pub async fn today() -> Page {
    render("today")
}

pub async fn this_week() -> Page {
    render("next-seven-days")
}

pub async fn next_thirty_days() -> Page {
    render("next-thirty-days")
}

pub async fn completed() -> Page {
    render("completed")
}

/// #18 adds the task lists.
fn render(view: &str) -> Page {
    inertia::render("views/Show", props! { view => view })
}
