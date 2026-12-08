use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_events", |table| {
            table.uuid("id").primary();
            table
                .foreign_id("actor_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("subject_type");
            table.string("subject_id");
            table.jsonb("metadata");
            table.ip_address("ip").nullable();
            table.timestamp("created_at").use_current();

            table.index(["subject_type", "subject_id"]);
            table.index("actor_id");
            table.index("created_at");
        })
        .await
}
