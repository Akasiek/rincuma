use super::ProjectError;

const DUPLICATE_NAME: &str = "A project with this name already exists.";

pub(super) async fn ensure_name_available(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    except_id: Option<i64>,
) -> Result<(), ProjectError> {
    if crate::db::Project::is_name_taken(db, owner_id, name, except_id).await? {
        return Err(ProjectError::conflict(DUPLICATE_NAME));
    }
    Ok(())
}

/// A concurrent request may take the name between the check and the write; the unique index then rejects it.
pub(super) async fn name_conflict_or(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    except_id: Option<i64>,
    error: toasty::Error,
) -> ProjectError {
    match ensure_name_available(db, owner_id, name, except_id).await {
        Err(conflict @ ProjectError::Conflict(..)) => conflict,
        _ => error.into(),
    }
}
