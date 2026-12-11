use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("templates", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.string("description").nullable();
            table.text("body");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await
}
