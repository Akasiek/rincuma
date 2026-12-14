mod handlers;
mod request;
mod response;
mod routes;
mod unique_name;

pub(crate) use routes::router;
pub(super) type TagError = super::error::ResourceError<crate::db::Tag>;
