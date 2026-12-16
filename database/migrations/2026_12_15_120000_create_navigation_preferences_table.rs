use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("navigation_preferences", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.boolean("projects_open").nullable();
            table.boolean("tags_open").nullable();
            table.string("default_view").nullable();
            table.json("built_in_view_order").nullable();
            table.json("hidden_built_in_views").nullable();
            table.timestamps();
        })
        .await
}
