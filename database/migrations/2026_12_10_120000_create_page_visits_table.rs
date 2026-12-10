use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("page_visits", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("page_id").constrained().cascade_on_delete();
            table.timestamp("visited_at").use_current();

            table.unique(["user_id", "page_id"]);
            table.index(["user_id", "visited_at"]);
        })
        .await
}
