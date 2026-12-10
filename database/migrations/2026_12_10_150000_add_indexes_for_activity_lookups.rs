use laravel::db::AnyTransaction;

/// Indexes for lookups that otherwise scan whole tables once the audit log and visits grow: someone's
/// latest activity (Team, Home), events of one kind (the audit log's tabs), and the visits and stars
/// erased along with a page when the trash is emptied.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("audit_events", |table| {
            table.drop_index("audit_events_actor_id_index");
            table.index(["actor_id", "created_at"]);
            table.index(["action", "created_at"]);
        })
        .await?;
    tx.schema()
        .alter("page_visits", |table| {
            table.index("page_id");
        })
        .await?;
    tx.schema()
        .alter("stars", |table| {
            table.index("page_id");
        })
        .await
}
