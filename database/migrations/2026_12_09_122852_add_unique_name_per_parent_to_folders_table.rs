use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The schema builder's unique index treats NULLs as distinct, which would let root folders
    // (NULL parent_id) share a name.
    tx.query("CREATE UNIQUE INDEX folders_parent_id_name_unique ON folders (parent_id, name) NULLS NOT DISTINCT")
        .statement()
        .await?;

    Ok(())
}
