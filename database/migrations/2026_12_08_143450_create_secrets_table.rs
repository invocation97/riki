use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("secrets", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("page_id").constrained().cascade_on_delete();
            table.string("label");
            table.text("value");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("updated_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.index("page_id");
        })
        .await
}
