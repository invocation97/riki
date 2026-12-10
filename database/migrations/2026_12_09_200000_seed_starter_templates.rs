use laravel::db::AnyTransaction;
use laravel::model::create;

use crate::actions::templates::STARTERS;
use crate::models::Template;

/// The starters become ordinary templates, so a team can change or delete them like its own.
pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for starter in STARTERS {
        // A team may already have a template by this name, and theirs stays as it is.
        if Template::query().filter(Template::name.eq(starter.name)).exists().await? {
            continue;
        }

        create!(Template {
            name: starter.name,
            description: starter.description,
            body: starter.body,
        })
        .await?;
    }

    Ok(())
}
