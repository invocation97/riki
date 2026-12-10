use laravel::db::AnyTransaction;

/// Someone whose access was removed stays on record, so their name still stands on what they wrote and did.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("removed_at").nullable();
        })
        .await
}
