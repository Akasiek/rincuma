use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Project {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn update(user: &User, project: &Project) -> bool {
        user.id == project.user_id
    }
}
