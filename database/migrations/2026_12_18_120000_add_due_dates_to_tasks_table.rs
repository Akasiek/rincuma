use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.timestamp("due_at").nullable();
            table.date("due_on").nullable();
        })
        .await
}
