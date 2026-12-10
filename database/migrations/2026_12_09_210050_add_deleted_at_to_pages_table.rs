use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pages", |table| {
            table.soft_deletes();
            table
                .foreign_id("deleted_by_id")
                .nullable()
                .references("users")
                .null_on_delete();

            table.index("deleted_at");
        })
        .await
}
