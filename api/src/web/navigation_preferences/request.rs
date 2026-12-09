use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Section {
    Projects,
    Tags,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SaveSection {
    pub(super) open: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SaveDefaultView {
    pub(super) view: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SaveBuiltInViews {
    pub(super) order: Vec<String>,
    pub(super) hidden: Vec<String>,
}
