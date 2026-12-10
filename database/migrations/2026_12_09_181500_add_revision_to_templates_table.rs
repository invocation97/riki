use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("templates", |table| {
            table.integer("revision").default(0);
        })
        .await
}
