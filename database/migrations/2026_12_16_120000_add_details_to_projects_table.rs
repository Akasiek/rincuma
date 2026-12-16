use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("projects", |table| {
            table.text("description").nullable();
            table.string("color").nullable();
            table.timestamp("archived_at").nullable();
        })
        .await
}
