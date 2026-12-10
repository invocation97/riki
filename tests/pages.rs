use app::models::{AccessLevel, Folder, FolderGrant, Page, Template, User};
use laravel::model::create;
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

async fn admin() -> laravel::Result<User> {
    User::factory().admin().with_two_factor(SECRET).create().await
}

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
async fn a_reader_can_open_a_page(app: Application) -> laravel::Result<()> {
    let company = Folder::factory().create().await?;
    let folder = Folder::factory().child_of(&company).create().await?;
    let page = page_in(&folder).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.get(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("pages/Show")
        .equals("page.title", page.title.as_str())
        .equals("page.body", page.body.as_str())
        .equals("page.revision", 1)
        .equals("folder.name", folder.name.as_str())
        .has_count("ancestors", 0)
        .equals("can.update", false)
        .equals("can.delete", false)
        .has_count("templates", 0);

    Ok(())
}

#[laravel::test]
async fn the_editor_saves_as_you_type(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    app.put(format!("/pages/{}", page.id))
        .acting_as(&editor)
        .json(json!({ "title": "Runbook", "body": "# Steps\n\n  indented", "revision": 1 }))
        .await
        .assert_ok()
        .assert_json(json!({ "revision": 2 }));

    app.get(format!("/pages/{}", page.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("page.title", "Runbook")
        .equals("page.body", "# Steps\n\n  indented")
        .equals("page.revision", 2)
        .equals("page.updated_by", editor.name.as_str())
        .equals("can.update", true);

    Ok(())
}

#[laravel::test]
async fn a_stale_save_does_not_overwrite_someone_elses(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let first = member_with(&folder, AccessLevel::Editor).await?;
    let second = member_with(&folder, AccessLevel::Editor).await?;
    let url = format!("/pages/{}", page.id);

    app.put(&url)
        .acting_as(&first)
        .json(json!({ "title": "First", "body": "mine", "revision": 1 }))
        .await
        .assert_ok();

    app.put(&url)
        .acting_as(&second)
        .json(json!({ "title": "Second", "body": "theirs", "revision": 1 }))
        .await
        .assert_status(409)
        .assert_json(json!({ "updated_by": first.name }));

    app.assert_database_has(
        "pages",
        json!({ "id": page.id, "title": "First", "body": "mine", "revision": 2 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn pages_in_hidden_folders_do_not_exist_for_outsiders(app: Application) -> laravel::Result<()> {
    let page = page_in(&Folder::factory().create().await?).await?;
    let elsewhere = Folder::factory().create().await?;
    let outsider = member_with(&elsewhere, AccessLevel::Manager).await?;
    let url = format!("/pages/{}", page.id);

    app.get(&url).acting_as(&outsider).await.assert_not_found();
    app.put(&url)
        .acting_as(&outsider)
        .json(json!({ "title": "Taken over", "revision": 1 }))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&outsider).await.assert_not_found();

    app.assert_database_missing("pages", json!({ "title": "Taken over" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) -> laravel::Result<()> {
    let page = page_in(&Folder::factory().create().await?).await?;

    app.get(format!("/pages/{}", page.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_new_page_opens_straight_away(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    let response = app
        .post(format!("/folders/{}/pages", folder.id))
        .acting_as(&editor)
        .await;

    let page = Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .first_or_fail()
        .await?;

    response.assert_redirect_to(format!("/pages/{}", page.id));

    app.assert_database_has(
        "pages",
        json!({
            "folder_id": folder.id,
            "title": "Untitled",
            "body": "",
            "created_by_id": editor.id,
            "updated_by_id": editor.id,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn editors_get_templates_to_start_from(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    Template::factory().create().await?;

    app.get(format!("/pages/{}", page.id))
        .acting_as(&member_with(&folder, AccessLevel::Editor).await?)
        .await
        .assert_inertia()
        .has_count("templates", 6)
        .each("templates", |starting_point| {
            starting_point.has("key").has("name").has("body").etc()
        });

    Ok(())
}

#[laravel::test]
async fn a_page_needs_a_title(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;

    app.put(format!("/pages/{}", page.id))
        .acting_as(&admin().await?)
        .json(json!({ "title": "  ", "body": "Orphaned text", "revision": 1 }))
        .await
        .assert_status(422);

    app.assert_database_has("pages", json!({ "id": page.id, "title": page.title }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_add_change_or_delete_pages(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.post(format!("/folders/{}/pages", folder.id))
        .acting_as(&reader)
        .form([("title", "Sneaky")])
        .await
        .assert_forbidden();
    app.put(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .json(json!({ "title": "Sneaky", "revision": 1 }))
        .await
        .assert_forbidden();
    app.delete(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    app.assert_database_count("pages", 1).await;
    app.assert_database_missing("pages", json!({ "title": "Sneaky" })).await;

    Ok(())
}

#[laravel::test]
async fn access_from_a_parent_folder_reaches_its_pages(app: Application) -> laravel::Result<()> {
    let company = Folder::factory().create().await?;
    let team = Folder::factory().child_of(&company).create().await?;
    let page = page_in(&team).await?;
    let editor = member_with(&company, AccessLevel::Editor).await?;

    app.get(format!("/pages/{}", page.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("ancestors", 1)
        .equals("ancestors.0.name", company.name.as_str())
        .equals("can.update", true);

    Ok(())
}

#[laravel::test]
async fn an_editor_moves_a_page_to_another_folder_they_edit(app: Application) -> laravel::Result<()> {
    let from = Folder::factory().create().await?;
    let to = Folder::factory().create().await?;
    let elsewhere = Folder::factory().create().await?;
    let page = page_in(&from).await?;
    let editor = member_with(&from, AccessLevel::Editor).await?;

    create!(FolderGrant {
        folder_id: to.id,
        user_id: editor.id,
        level: AccessLevel::Editor
    })
    .await?;

    app.post(format!("/pages/{}/moves", page.id))
        .acting_as(&editor)
        .form([("folder_id", elsewhere.id.to_string().as_str())])
        .await
        .assert_not_found();

    app.post(format!("/pages/{}/moves", page.id))
        .acting_as(&editor)
        .from(&format!("/pages/{}", page.id))
        .form([("folder_id", to.id.to_string().as_str())])
        .await
        .assert_redirect_to(format!("/pages/{}", page.id));

    assert_eq!(Page::find_or_fail(page.id).await?.folder_id, to.id);
    app.assert_database_has(
        "audit_events",
        json!({ "action": "page_moved", "actor_id": editor.id, "subject_id": page.id.to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_move_a_page(app: Application) -> laravel::Result<()> {
    let from = Folder::factory().create().await?;
    let to = Folder::factory().create().await?;
    let page = page_in(&from).await?;

    app.post(format!("/pages/{}/moves", page.id))
        .acting_as(&member_with(&from, AccessLevel::Reader).await?)
        .form([("folder_id", to.id.to_string().as_str())])
        .await
        .assert_forbidden();

    assert_eq!(Page::find_or_fail(page.id).await?.folder_id, from.id);

    Ok(())
}
