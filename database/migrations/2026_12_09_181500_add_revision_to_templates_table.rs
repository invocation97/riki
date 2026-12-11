use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("templates", |table| {
            table.integer("revision").default(0);
        })
        .await
}
