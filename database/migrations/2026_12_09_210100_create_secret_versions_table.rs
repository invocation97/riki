use laravel::db::AnyTransaction;
use laravel::model::create;

use crate::models::{Secret, SecretVersion};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("secret_versions", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("secret_id").constrained().cascade_on_delete();
            table.text("value");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("created_at").use_current();

            table.index(["secret_id", "created_at"]);
        })
        .await?;

    // Every secret starts its history with the value it holds today.
    for secret in Secret::query().get().await? {
        create!(SecretVersion {
            secret_id: secret.id,
            value: secret.value.clone(),
            created_by_id: secret.updated_by_id,
        })
        .await?;
    }

    Ok(())
}
