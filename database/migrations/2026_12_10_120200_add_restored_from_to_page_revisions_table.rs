use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("page_revisions", |table| {
            table.integer("restored_from").nullable();
        })
        .await
}
