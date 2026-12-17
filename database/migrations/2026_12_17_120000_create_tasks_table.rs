use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.string("priority").default("none");
            table.foreign_id("project_id").nullable().constrained().null_on_delete();
            table.timestamp("completed_at").nullable();
            table.timestamp("deleted_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("task_tags", |table| {
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.primary(["task_id", "tag_id"]);
        })
        .await
}
