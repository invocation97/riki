use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("page_revisions", |table| {
            table.integer("restored_from").nullable();
        })
        .await
}
