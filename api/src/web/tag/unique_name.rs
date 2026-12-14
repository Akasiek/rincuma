use super::TagError;

const DUPLICATE_NAME: &str = "A tag with this name already exists.";

pub(super) async fn ensure_name_available(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    except_id: Option<i64>,
) -> Result<(), TagError> {
    if crate::db::Tag::is_name_taken(db, owner_id, name, except_id).await? {
        return Err(TagError::conflict(DUPLICATE_NAME));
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
) -> TagError {
    match ensure_name_available(db, owner_id, name, except_id).await {
        Err(conflict @ TagError::Conflict(..)) => conflict,
        _ => error.into(),
    }
}
