use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notification_settings", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.string("provider");
            table.boolean("enabled").default(false);
            table.text("url");
            // Encrypted, so its length varies.
            table.text("authorization").nullable();
            table.timestamps();
        })
        .await?;

    // The reminder scan reads the tasks due in one minute.
    tx.schema()
        .alter("tasks", |table| {
            table.index("due_at");
        })
        .await
}
