use app::models::{Folder, Page, Secret};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_folder_loads_its_children_and_parent(_app: Application) -> laravel::Result<()> {
    let root = Folder::factory().create().await?;
    let child = Folder::factory().child_of(&root).create().await?;

    let root = Folder::query().with(Folder::children).find_or_fail(root.id).await?;
    assert_eq!(root.children.len(), 1);
    assert_eq!(root.children[0].id, child.id);

    let child = Folder::query().with(Folder::parent).find_or_fail(child.id).await?;
    assert_eq!(child.parent.as_ref().map(|parent| parent.id), Some(root.id));

    Ok(())
}

#[laravel::test]
async fn secret_values_are_encrypted_at_rest(_app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = create!(Page {
        folder_id: folder.id,
        title: "Production",
        body: ""
    })
    .await?;
    let secret = create!(Secret {
        page_id: page.id,
        label: "Password",
        value: "somepass123"
    })
    .await?;
    let id = secret.id;

    let stored: String = db::query!("SELECT value FROM secrets WHERE id = {id}")
        .scalar()
        .await?
        .expect("secret row");
    assert_ne!(stored, "somepass123");

    let secret = Secret::find_or_fail(id).await?;
    assert_eq!(secret.value.as_str(), "somepass123");

    Ok(())
}
