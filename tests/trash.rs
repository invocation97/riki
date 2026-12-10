use app::actions::pages;
use app::models::{AccessLevel, Folder, FolderGrant, Page, Secret, User};
use laravel::model::create;
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

async fn member_with(folder: &Folder, level: AccessLevel) -> laravel::Result<User> {
    let user = User::factory().with_two_factor(SECRET).create().await?;

    create!(FolderGrant {
        folder_id: folder.id,
        user_id: user.id,
        level
    })
    .await?;

    Ok(user)
}

async fn page_in(folder: &Folder) -> laravel::Result<Page> {
    Page::factory().for_(Page::folder, folder).create().await
}

#[laravel::test]
async fn a_deleted_page_goes_to_the_trash(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    Secret::factory().for_(Secret::page, &page).create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    // The toast saying so offers to take it back.
    app.delete(format!("/pages/{}", page.id))
        .acting_as(&editor)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("folders/Show")
        .equals("folder.id", folder.id.to_string())
        .flash("toast_action.label", "Undo")
        .flash("toast_action.href", format!("/pages/{}/restores", page.id));

    // It's out of sight everywhere but the trash, and nothing in it is erased yet.
    app.get(format!("/pages/{}", page.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.get(format!("/folders/{}", folder.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("pages", 0);
    app.get("/trash")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .component("trash/Index")
        .has_count("pages.data", 1)
        .equals("pages.data.0.title", page.title.as_str())
        .equals("pages.data.0.deleted_by", editor.name.as_str());
    app.assert_database_count("secrets", 1).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "page_deleted", "actor_id": editor.id, "subject_id": page.id.to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_editor_restores_a_page_from_the_trash(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.delete(format!("/pages/{}", page.id)).acting_as(&editor).await;

    // Readers can't bring pages back, so their trash stays empty.
    app.get("/trash")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("pages.data", 0);
    app.post(format!("/pages/{}/restores", page.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    app.post(format!("/pages/{}/restores", page.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to(format!("/pages/{}", page.id));

    app.get(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_page_left_in_the_trash_is_erased(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let kept = page_in(&folder).await?;
    let page = page_in(&folder).await?;
    Secret::factory().for_(Secret::page, &page).create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    app.delete(format!("/pages/{}", page.id)).acting_as(&editor).await;

    app.travel(29.days());
    pages::empty_trash().await?;
    app.assert_database_count("pages", 2).await;

    app.travel(2.days());
    pages::empty_trash().await?;
    app.assert_database_count("pages", 1).await;
    app.assert_database_count("secrets", 0).await;
    assert!(Page::find(kept.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn only_an_admin_erases_trashed_pages_by_deleting_their_folder(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let manager = member_with(&folder, AccessLevel::Manager).await?;
    let admin = User::factory().admin().with_two_factor(SECRET).create().await?;

    app.delete(format!("/pages/{}", page.id)).acting_as(&manager).await;

    // A manager can't cut the trash period short, so the page's history stays until it's erased.
    app.delete(format!("/folders/{}", folder.id))
        .acting_as(&manager)
        .from(&format!("/folders/{}", folder.id))
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.assert_database_count("pages", 1).await;

    app.delete(format!("/folders/{}", folder.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_count("folders", 0).await;
    app.assert_database_count("pages", 0).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "folder_deleted", "metadata": { "folder": folder.name, "erased_pages": 1 } }),
    )
    .await;

    Ok(())
}
