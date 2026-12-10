use laravel::db::AnyTransaction;

/// Versions are counted from one, so a page's newest version number is also how many versions it has.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pages", |table| {
            table.integer("revision").default(1).change();
        })
        .await?;

    tx.query("UPDATE pages SET revision = revision + 1").statement().await?;

    // Through negative numbers, so no row lands on a number its neighbour still holds while the
    // unique (page_id, number) index is checked row by row.
    tx.query("UPDATE page_revisions SET number = -number - 1").statement().await?;
    tx.query("UPDATE page_revisions SET number = -number, restored_from = restored_from + 1")
        .statement()
        .await?;

    tx.query(
        "UPDATE audit_events SET metadata = jsonb_set(metadata, '{revision}', to_jsonb((metadata->>'revision')::int + 1)) \
         WHERE jsonb_typeof(metadata->'revision') = 'number'",
    )
    .statement()
    .await?;
    tx.query(
        "UPDATE audit_events \
         SET metadata = jsonb_set(metadata, '{restored_revision}', to_jsonb((metadata->>'restored_revision')::int + 1)) \
         WHERE jsonb_typeof(metadata->'restored_revision') = 'number'",
    )
    .statement()
    .await?;

    Ok(())
}
