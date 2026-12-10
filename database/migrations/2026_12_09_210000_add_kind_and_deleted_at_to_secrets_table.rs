use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("secrets", |table| {
            table.string("kind").default("secret");
            table.soft_deletes();
        })
        .await
}
