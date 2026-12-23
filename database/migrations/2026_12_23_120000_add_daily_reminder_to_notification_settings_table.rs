use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("notification_settings", |table| {
            table.boolean("daily_reminder_enabled").default(false);
            table.time("daily_reminder_time").default("12:00");
            table.string("daily_reminder_time_zone").nullable();
        })
        .await
}
