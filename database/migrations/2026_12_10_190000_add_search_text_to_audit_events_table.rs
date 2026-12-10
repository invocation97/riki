use laravel::db::AnyTransaction;

/// Searching the audit log matched five metadata keys with ILIKE across every row: seconds at a
/// million events. One stored column with a trigram index answers the same search from the index.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm").statement().await?;

    tx.query(
        "ALTER TABLE audit_events ADD COLUMN search_text text GENERATED ALWAYS AS (\
         coalesce(metadata->>'label', '') || E'\\n' || coalesce(metadata->>'title', '') || E'\\n' || \
         coalesce(metadata->>'folder', '') || E'\\n' || coalesce(metadata->>'email', '') || E'\\n' || \
         coalesce(metadata->>'name', '')) STORED",
    )
    .statement()
    .await?;

    tx.query("CREATE INDEX audit_events_search_text_index ON audit_events USING gin (search_text gin_trgm_ops)")
        .statement()
        .await?;

    Ok(())
}
