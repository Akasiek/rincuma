use super::{task::Task, user::User};
use jiff::Timestamp;
use toasty::{Deferred, Model};

#[derive(Debug, Model)]
pub(crate) struct Tag {
    #[key]
    #[auto]
    pub(crate) id: i64,

    pub(crate) name: String,
    pub(crate) color: Option<String>,
    pub(crate) created_at: Timestamp,
    pub(crate) updated_at: Timestamp,

    #[index]
    pub(crate) owner_id: i64,
    #[belongs_to(key = owner_id, references = id)]
    pub(crate) owner: Deferred<User>,

    #[has_many]
    pub(crate) task_tags: Deferred<Vec<TaskTag>>,

    #[has_many(via = task_tags.task)]
    pub(crate) tasks: Deferred<Vec<Task>>,
}

impl Tag {
    pub(crate) async fn get_owned(
        executor: &mut dyn toasty::Executor,
        id: i64,
        owner_id: i64,
    ) -> toasty::Result<Option<Self>> {
        Ok(Self::filter_by_id(id)
            .first()
            .exec(executor)
            .await?
            .filter(|tag| tag.owner_id == owner_id))
    }

    /// Compares names like the database unique index: ignoring case and surrounding whitespace.
    pub(crate) async fn is_name_taken(
        executor: &mut dyn toasty::Executor,
        owner_id: i64,
        name: &str,
        except_id: Option<i64>,
    ) -> toasty::Result<bool> {
        let name_key = name.trim().to_lowercase();
        let tags = Self::filter_by_owner_id(owner_id).exec(executor).await?;
        Ok(tags
            .into_iter()
            .any(|tag| Some(tag.id) != except_id && tag.name.trim().to_lowercase() == name_key))
    }
}

#[derive(Debug, Model)]
#[key(task_id, tag_id)]
pub(crate) struct TaskTag {
    #[index]
    pub(crate) task_id: i64,

    #[belongs_to(key = task_id, references = id)]
    pub(crate) task: Deferred<Task>,

    #[index]
    pub(crate) tag_id: i64,

    #[belongs_to(key = tag_id, references = id)]
    pub(crate) tag: Deferred<Tag>,
}
