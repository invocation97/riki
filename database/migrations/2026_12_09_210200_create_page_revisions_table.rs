use laravel::db::{self, AnyTransaction, Json, values};
use laravel::str;

use crate::actions::secrets;
use crate::models::Page;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("page_revisions", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("page_id").constrained().cascade_on_delete();
            table.integer("number");
            table.string("title");
            table.text("body");
            table.jsonb("secret_versions");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("created_at").use_current();

            table.unique(["page_id", "number"]);
        })
        .await?;

    // Every page starts its history with the text it holds today. Written as plain rows, because
    // the revision model gains columns in later migrations.
    for page in Page::query().get().await? {
        let secret_versions = secrets::current_versions(&page).await?;

        db::table("page_revisions")
            .insert(values! {
                id: str::uuid7(),
                page_id: page.id,
                number: page.revision,
                title: page.title.clone(),
                body: page.body.clone(),
                secret_versions: Json(secret_versions),
                created_by_id: page.updated_by_id,
            })
            .await?;
    }

    Ok(())
}
