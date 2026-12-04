use laravel::db::{self, AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.text("description").nullable();
            table.timestamps();

            table.index(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("monitors", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.string("url").length(2048);
            table.integer("interval_seconds").default(60);
            table.integer("timeout_ms").default(10_000);
            table.integer("failure_threshold").default(2);
            table.boolean("is_paused").default(false);
            table.string("status").length(16).default("pending");
            table.integer("consecutive_failures").default(0);
            table.integer("last_response_ms").nullable();
            table.timestamp("last_checked_at").nullable();
            table.timestamp("next_check_at").use_current();
            table.timestamps();

            table.index(["project_id"]);
            table.check("monitors_interval_seconds_check", col("interval_seconds").between(30, 86_400));
            table.check("monitors_timeout_ms_check", col("timeout_ms").between(1_000, 30_000));
            table.check("monitors_failure_threshold_check", col("failure_threshold").between(1, 10));
        })
        .await?;

    tx.schema()
        .create("checks", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.boolean("is_up");
            table.integer("status_code").nullable();
            table.integer("response_time_ms").nullable();
            table.string("error").nullable();
            table.timestamp("checked_at");

            table.index(["monitor_id", "checked_at"]);
            table.index(["checked_at"]);
        })
        .await?;

    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.string("cause");
            table.timestamp("started_at");
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["monitor_id", "started_at"]);
        })
        .await?;

    // The scheduler only ever scans unpaused monitors by due time...
    db::query!(tx, "CREATE INDEX monitors_due_index ON monitors (next_check_at) WHERE NOT is_paused")
        .statement()
        .await?;

    // At most one open incident per monitor, enforced by the database rather than by timing...
    db::query!(
        tx,
        "CREATE UNIQUE INDEX incidents_one_open_per_monitor ON incidents (monitor_id) WHERE resolved_at IS NULL"
    )
    .statement()
    .await?;

    Ok(())
}
