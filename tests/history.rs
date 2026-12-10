use app::models::{AccessLevel, Folder, FolderGrant, Page, PageRevision, Secret, User};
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

/// A page made the way the app makes one, so it starts with its first revision.
async fn new_page(app: &Application, folder: &Folder, editor: &User) -> laravel::Result<Page> {
    app.post(format!("/folders/{}/pages", folder.id))
        .acting_as(editor)
        .form([("title", "Stripe")])
        .await;

    Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .first_or_fail()
        .await
}

async fn save(app: &Application, page: &Page, editor: &User, body: &str) -> laravel::Result<()> {
    let revision = Page::find_or_fail(page.id).await?.revision;

    app.put(format!("/pages/{}", page.id))
        .acting_as(editor)
        .json(json!({ "title": "Stripe", "body": body, "revision": revision }))
        .await
        .assert_ok();

    Ok(())
}

async fn revision(page: &Page, number: i32) -> laravel::Result<PageRevision> {
    PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .filter(PageRevision::number.eq(number))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn every_save_is_kept(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;
    let page = new_page(&app, &folder, &editor).await?;

    save(&app, &page, &editor, "First draft").await?;
    save(&app, &page, &editor, "Second draft").await?;

    app.get(format!("/pages/{}/revisions", page.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("pages/History")
        .has_count("revisions", 3)
        .equals("revisions.0.summary", "Edited text")
        .equals("revisions.2.summary", "Created the page")
        .equals("selected.number", 3)
        .equals("selected.is_current", true)
        // The current version is compared with the one before it.
        .equals("from.body", "First draft")
        .equals("to.body", "Second draft")
        .equals("can.restore", false);

    let first = revision(&page, 2).await?;

    // An older version is compared with the current one, or with whichever version is asked for.
    app.get(format!("/revisions/{}", first.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("selected.body", "First draft")
        .equals("selected.is_current", false)
        .equals("from.number", 2)
        .equals("to.number", 3);
    app.get(format!("/revisions/{}?to=1", first.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("from.number", 2)
        .equals("to.number", 1)
        .equals("to.body", "");

    Ok(())
}

#[laravel::test]
async fn an_old_revision_shows_the_values_secrets_held_then(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let page = new_page(&app, &folder, &editor).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "kind": "variable", "label": "Username", "value": "old@example.com" }))
        .await;
    let id = created.json()["id"].as_str().unwrap().to_owned();
    save(&app, &page, &editor, &format!("{{{{secret {id}}}}}")).await?;

    app.put(format!("/secrets/{id}"))
        .acting_as(&editor)
        .json(json!({ "label": "Username", "value": "new@example.com" }))
        .await
        .assert_ok();
    save(&app, &page, &editor, &format!("Login:\n\n{{{{secret {id}}}}}")).await?;

    // Version 2 compared with the current version 3: the value at each end, and where it changed.
    app.get(format!("/revisions/{}", revision(&page, 2).await?.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("secrets.0.from.value", "old@example.com")
        .equals("secrets.0.to.value", "new@example.com")
        .equals("secrets.0.replaced_in", 3)
        .equals("revisions.0.summary", "Changed Username, edited text")
        .equals("revisions.1.summary", "Added Username");

    // The current version compares with the one before it, so the list still shows where the old value went.
    app.get(format!("/revisions/{}", revision(&page, 3).await?.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("from.number", 2)
        .equals("secrets.0.replaced_in", 3);

    Ok(())
}

#[laravel::test]
async fn restoring_a_revision_saves_it_as_the_newest(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;
    let page = new_page(&app, &folder, &editor).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "hunter2" }))
        .await;
    let id = created.json()["id"].as_str().unwrap().to_owned();
    save(&app, &page, &editor, &format!("Keys\n\n{{{{secret {id}}}}}")).await?;

    // The secret is deleted and its line removed, then the older text is brought back.
    app.delete(format!("/secrets/{id}"))
        .acting_as(&editor)
        .await
        .assert_no_content();
    save(&app, &page, &editor, "Keys").await?;
    let with_secret = revision(&page, 2).await?;

    app.post(format!("/revisions/{}/restores", with_secret.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.post(format!("/revisions/{}/restores", with_secret.id))
        .acting_as(&editor)
        .await
        .assert_redirect_to(format!("/pages/{}", page.id));

    let restored = Page::find_or_fail(page.id).await?;
    assert_eq!(restored.body, with_secret.body);
    assert_eq!(restored.revision, 4);
    assert!(
        Secret::find_or_fail(id.parse::<laravel::str::Uuid>().unwrap())
            .await?
            .deleted_at
            .is_none()
    );
    app.assert_database_count("page_revisions", 4).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "page_revision_restored", "actor_id": editor.id, "subject_id": page.id.to_string() }),
    )
    .await;

    app.get(format!("/pages/{}/revisions", page.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("revisions.0.summary", "Restored version 2");

    Ok(())
}

#[laravel::test]
async fn each_earlier_value_names_the_versions_that_used_it(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let page = new_page(&app, &folder, &editor).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "first" }))
        .await;
    let id = created.json()["id"].as_str().unwrap().to_owned();
    let body = format!("{{{{secret {id}}}}}");
    save(&app, &page, &editor, &body).await?;
    save(&app, &page, &editor, &format!("{body}\n\nStill the first value")).await?;

    app.put(format!("/secrets/{id}"))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "second" }))
        .await
        .assert_ok();
    save(&app, &page, &editor, &body).await?;
    // Text without the secret's line doesn't use any of its values, though the secret is still there.
    save(&app, &page, &editor, "Moved elsewhere for now").await?;
    save(&app, &page, &editor, &body).await?;

    let versions = app
        .get(format!("/secrets/{id}/versions"))
        .acting_as(&editor)
        .await
        .json();
    let numbers = |index: usize| -> Vec<i64> {
        versions["versions"][index]["revisions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|revision| revision["number"].as_i64().unwrap())
            .collect()
    };

    // Version 1 was saved before the secret existed; versions 2 and 3 held the first value, versions 4 and 6
    // the second, and version 5 left it out.
    assert_eq!(numbers(0), [4, 6]);
    assert_eq!(numbers(1), [2, 3]);
    assert_eq!(versions["page"]["title"], "Stripe");

    Ok(())
}

#[laravel::test]
async fn history_is_hidden_from_outsiders(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let outsider = User::factory().with_two_factor(SECRET).create().await?;
    let page = new_page(&app, &folder, &editor).await?;

    app.get(format!("/pages/{}/revisions", page.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.get(format!("/revisions/{}", revision(&page, 1).await?.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    Ok(())
}
