use laravel::db::AnyTransaction;

/// The kind a secret had when each value was set, so a value set as a secret stays masked after the
/// secret becomes a variable. Earlier values take the secret's kind today, which is how they were shown.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("secret_versions", |table| {
            table.string("kind").default("secret");
        })
        .await?;

    tx.query("UPDATE secret_versions SET kind = secrets.kind FROM secrets WHERE secrets.id = secret_versions.secret_id")
        .statement()
        .await?;

    Ok(())
}
