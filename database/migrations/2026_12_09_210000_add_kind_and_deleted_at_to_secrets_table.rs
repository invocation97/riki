use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("secrets", |table| {
            table.string("kind").default("secret");
            table.soft_deletes();
        })
        .await
}
