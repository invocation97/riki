use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pages", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("folder_id").constrained().restrict_on_delete();
            table.string("title");
            table.text("body");
            table.integer("position").default(0);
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

            table.index(["folder_id", "position"]);
        })
        .await
}
