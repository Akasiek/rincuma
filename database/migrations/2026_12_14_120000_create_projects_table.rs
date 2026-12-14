use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.timestamps();
        })
        .await?;

    // The schema builder has no expression indexes, so names are kept unique per user in SQL.
    tx.query("CREATE UNIQUE INDEX projects_user_id_name_unique ON projects (user_id, lower(btrim(name)))")
        .statement()
        .await?;

    Ok(())
}
