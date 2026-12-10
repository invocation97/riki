use app::models::{AccessLevel, Folder, FolderGrant, Page, Secret, SecretVersion, User};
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
async fn an_editor_adds_a_secret_to_a_page(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    app.post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Root password", "value": "  correct horse  " }))
        .await
        .assert_created()
        .assert_json(json!({ "label": "Root password" }));

    let secret = Secret::query()
        .filter(Secret::page_id.eq(page.id))
        .first_or_fail()
        .await?;

    // Whitespace belongs to the value, and the database only ever sees it encrypted.
    assert_eq!(secret.value.as_str(), "  correct horse  ");
    app.assert_database_missing("secrets", json!({ "value": "  correct horse  " }))
        .await;
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": editor.id, "action": "secret_created", "subject_id": secret.id.to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_secret_needs_a_label_and_a_value(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;

    app.post(format!("/pages/{}/secrets", page.id))
        .acting_as(&member_with(&folder, AccessLevel::Editor).await?)
        .json(json!({ "label": "", "value": "" }))
        .await
        .assert_status(422);

    app.assert_database_count("secrets", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_reader_reveals_a_secret_and_the_reveal_is_recorded(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let secret = Secret::factory()
        .for_(Secret::page, &page_in(&folder).await?)
        .create()
        .await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.post(format!("/secrets/{}/reveals", secret.id))
        .acting_as(&reader)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "value": secret.value.as_str() }));

    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": reader.id, "action": "secret_revealed", "subject_id": secret.id.to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn secrets_in_hidden_folders_do_not_exist_for_outsiders(app: Application) -> laravel::Result<()> {
    let secret = Secret::factory()
        .for_(Secret::page, &page_in(&Folder::factory().create().await?).await?)
        .create()
        .await?;
    let outsider = member_with(&Folder::factory().create().await?, AccessLevel::Manager).await?;

    app.post(format!("/secrets/{}/reveals", secret.id))
        .acting_as(&outsider)
        .json(json!({}))
        .await
        .assert_not_found();
    app.put(format!("/secrets/{}", secret.id))
        .acting_as(&outsider)
        .json(json!({ "label": "Mine now", "value": "x" }))
        .await
        .assert_not_found();
    app.delete(format!("/secrets/{}", secret.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.assert_database_count("secrets", 1).await;
    app.assert_database_count("audit_events", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_change_secrets(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let secret = Secret::factory().for_(Secret::page, &page).create().await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.post(format!("/pages/{}/secrets", page.id))
        .acting_as(&reader)
        .json(json!({ "label": "Sneaky", "value": "x" }))
        .await
        .assert_forbidden();
    app.put(format!("/secrets/{}", secret.id))
        .acting_as(&reader)
        .json(json!({ "label": "Sneaky" }))
        .await
        .assert_forbidden();
    app.delete(format!("/secrets/{}", secret.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    app.assert_database_count("secrets", 1).await;

    Ok(())
}

#[laravel::test]
async fn renaming_a_secret_keeps_its_value(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let secret = Secret::factory()
        .for_(Secret::page, &page_in(&folder).await?)
        .create()
        .await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    app.put(format!("/secrets/{}", secret.id))
        .acting_as(&editor)
        .json(json!({ "label": "Renamed" }))
        .await
        .assert_ok();

    let renamed = Secret::find_or_fail(secret.id).await?;
    assert_eq!(renamed.label, "Renamed");
    assert_eq!(renamed.value.as_str(), secret.value.as_str());

    app.put(format!("/secrets/{}", secret.id))
        .acting_as(&editor)
        .json(json!({ "label": "Renamed", "value": "rotated" }))
        .await
        .assert_ok();

    assert_eq!(Secret::find_or_fail(secret.id).await?.value.as_str(), "rotated");
    app.assert_database_has(
        "audit_events",
        json!({ "action": "secret_updated", "actor_id": editor.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_editor_deletes_a_secret(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let secret = Secret::factory()
        .for_(Secret::page, &page_in(&folder).await?)
        .create()
        .await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;

    app.delete(format!("/secrets/{}", secret.id))
        .acting_as(&editor)
        .await
        .assert_no_content();

    // It leaves the page, but the page's history still holds it.
    assert!(Secret::find_or_fail(secret.id).await?.deleted_at.is_some());
    app.post(format!("/secrets/{}/reveals", secret.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.get(format!("/pages/{}", secret.page_id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("secrets", 0);
    app.assert_database_has(
        "audit_events",
        json!({ "action": "secret_deleted", "actor_id": editor.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_variable_is_shown_without_a_reveal(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    app.post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "kind": "variable", "label": "Username", "value": "dev@example.com" }))
        .await
        .assert_created()
        .assert_json(json!({ "kind": "variable", "label": "Username", "value": "dev@example.com" }));
    app.post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "hunter2" }))
        .await
        .assert_created()
        .assert_json(json!({ "kind": "secret", "label": "Password", "value": null }));

    app.get(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("secrets", 2)
        .equals("secrets.0.value", "dev@example.com")
        .equals("secrets.1.value", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_secret_can_become_a_variable_and_back(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Login URL", "value": "hidden-value" }))
        .await;
    let id = created.json()["id"].as_str().unwrap().to_owned();
    let url = format!("/secrets/{id}");

    app.put(&url)
        .acting_as(&editor)
        .json(json!({ "kind": "variable", "label": "Login URL" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["value"]);
    app.put(&url)
        .acting_as(&editor)
        .json(json!({ "kind": "variable", "label": "Login URL", "value": "https://example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({ "kind": "variable", "value": "https://example.com" }));

    // The value set while it was a secret stays masked, and can't be put back unrevealed.
    let versions = app.get(format!("{url}/versions")).acting_as(&reader).await.json();
    assert_eq!(versions["versions"][0]["value"], "https://example.com");
    assert_eq!(versions["versions"][1]["value"], serde_json::Value::Null);
    let hidden = versions["versions"][1]["id"].as_str().unwrap().to_owned();
    app.post(format!("/secret-versions/{hidden}/restores"))
        .acting_as(&editor)
        .await
        .assert_status(409);

    app.put(&url)
        .acting_as(&editor)
        .json(json!({ "kind": "secret", "label": "Login URL" }))
        .await
        .assert_ok()
        .assert_json(json!({ "kind": "secret", "value": null }));
    let versions = app.get(format!("{url}/versions")).acting_as(&reader).await.json();
    assert_eq!(versions["versions"][0]["value"], serde_json::Value::Null);

    app.assert_database_count("audit_events", 3).await;

    Ok(())
}

#[laravel::test]
async fn changing_a_value_keeps_the_old_one(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "first" }))
        .await;
    let id = created.json()["id"].as_str().unwrap().to_owned();

    app.put(format!("/secrets/{id}"))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "second" }))
        .await
        .assert_ok();

    // The history lists both, newest first, without handing out either value.
    let history = app.get(format!("/secrets/{id}/versions")).acting_as(&reader).await;
    history.assert_ok().assert_json(
        json!({ "versions": [{ "is_current": true, "value": null }, { "is_current": false, "value": null }] }),
    );
    let first = history.json()["versions"][1]["id"].as_str().unwrap().to_owned();

    app.post(format!("/secret-versions/{first}/reveals"))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_json(json!({ "value": "first" }));
    app.assert_database_has(
        "audit_events",
        json!({ "action": "secret_revealed", "actor_id": reader.id, "subject_id": id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_editor_puts_an_old_value_back(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = page_in(&folder).await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;

    let created = app
        .post(format!("/pages/{}/secrets", page.id))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "first" }))
        .await;
    let id: laravel::str::Uuid = created.json()["id"].as_str().unwrap().parse().unwrap();
    let first = SecretVersion::query()
        .filter(SecretVersion::secret_id.eq(id))
        .first_or_fail()
        .await?;

    app.put(format!("/secrets/{id}"))
        .acting_as(&editor)
        .json(json!({ "label": "Password", "value": "second" }))
        .await
        .assert_ok();

    app.post(format!("/secret-versions/{}/restores", first.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.post(format!("/secret-versions/{}/restores", first.id))
        .acting_as(&editor)
        .await
        .assert_ok();

    assert_eq!(Secret::find_or_fail(id).await?.value.as_str(), "first");
    // Putting a value back is itself a change, so "second" stays in the history too.
    app.assert_database_count("secret_versions", 3).await;

    Ok(())
}
