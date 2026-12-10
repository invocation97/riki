use std::collections::HashMap;

use laravel::db::{self, AnyTransaction};
use laravel::str::Uuid;

use crate::actions::pages::summarize;
use crate::models::PageRevision;

/// The history list showed each save's summary by comparing every version's text on every visit.
/// Each save now stores its own, so the existing ones are worked out once here.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("page_revisions", |table| {
            table.text("summary").default("");
        })
        .await?;

    let pages = tx
        .query("SELECT DISTINCT page_id FROM page_revisions")
        .select_as::<Uuid>()
        .await?;

    for page_id in pages {
        let labels: HashMap<Uuid, String> = tx
            .query("SELECT id, label FROM secrets WHERE page_id = $1")
            .bind(page_id)
            .select_as::<Label>()
            .await?
            .into_iter()
            .map(|row| (row.id, row.label))
            .collect();
        let revisions = tx
            .query("SELECT * FROM page_revisions WHERE page_id = $1 ORDER BY number")
            .bind(page_id)
            .select_as::<PageRevision>()
            .await?;

        for (index, revision) in revisions.iter().enumerate() {
            let before = index.checked_sub(1).map(|before| &revisions[before]);
            let summary = summarize(
                &revision.title,
                &revision.body,
                &revision.secret_versions,
                before,
                &labels,
            );

            tx.query("UPDATE page_revisions SET summary = $1 WHERE id = $2")
                .bind(summary)
                .bind(revision.id)
                .statement()
                .await?;
        }
    }

    Ok(())
}

#[derive(db::FromRow)]
struct Label {
    id: Uuid,
    label: String,
}
