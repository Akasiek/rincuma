use laravel::db::{self, Builder};
use laravel::validation::invalid;

use crate::models::User;

/// Fails with a `name` error when one of `records` has `name`, ignoring case and outer spaces like
/// the unique index. Locks the owner's row first, so two requests can't both see a free name and save it.
pub async fn ensure_available<M>(user: &User, records: Builder<M>, name: &str, message: &str) -> laravel::Result<()> {
    User::query()
        .filter(User::id.eq(user.id))
        .lock_for_update()
        .first()
        .await?;

    let taken = records
        .filter(db::raw!("lower(btrim(name)) = lower(btrim({name}))"))
        .exists()
        .await?;

    if taken {
        invalid!(name => message);
    }

    Ok(())
}
