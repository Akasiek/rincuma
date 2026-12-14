mod handlers;
mod request;
mod response;
mod routes;
mod unique_name;

pub(crate) use routes::router;
pub(super) type ProjectError = super::error::ResourceError<crate::db::Project>;
