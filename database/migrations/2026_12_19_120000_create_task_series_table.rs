use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_series", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("frequency");
            table.integer("interval");
            table.string("time_zone");
            table.date_time("anchor");
            table.string("ends").default("never");
            table.date("ends_on").nullable();
            table.integer("ends_after").nullable();
            table.json("weekdays").nullable();
            table.integer("month_ordinal").nullable();
            table.integer("month_weekday").nullable();
            table.integer("occurrence_count").default(1);
            table.foreign_id("latest_task_id").nullable().references("tasks").null_on_delete();
            table.timestamp("stopped_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("tasks", |table| {
            table.foreign_id("series_id").nullable().references("task_series").null_on_delete();
            table.timestamp("scheduled_at").nullable();
            table.foreign_id("predecessor_task_id").nullable().references("tasks").null_on_delete();
            table.timestamp("recurrence_modified_at").nullable();
            table.foreign_id("stopped_series_id").nullable().references("task_series").null_on_delete();
        })
        .await
}
