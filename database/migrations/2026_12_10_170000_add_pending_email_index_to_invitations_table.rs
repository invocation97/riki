use laravel::db::AnyTransaction;

/// Only the newest invitation to an address may work, even when two admins invite it at once.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DELETE FROM invitations AS older USING invitations AS newer \
         WHERE older.accepted_at IS NULL AND newer.accepted_at IS NULL \
         AND older.email = newer.email AND older.id < newer.id",
    )
    .statement()
    .await?;

    tx.query("CREATE UNIQUE INDEX invitations_pending_email_unique ON invitations (email) WHERE accepted_at IS NULL")
        .statement()
        .await?;

    Ok(())
}
