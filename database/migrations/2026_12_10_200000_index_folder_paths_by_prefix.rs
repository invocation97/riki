use laravel::db::AnyTransaction;

/// A plain index on `path` can't serve `path LIKE 'prefix%'` outside the C collation, so finding
/// what's inside a folder read every folder. `text_pattern_ops` lets the prefix use the index.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("DROP INDEX folders_path_index").statement().await?;
    tx.query("CREATE INDEX folders_path_index ON folders (path text_pattern_ops)")
        .statement()
        .await?;

    Ok(())
}
