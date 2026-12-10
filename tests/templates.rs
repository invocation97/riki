use app::actions::secrets;
use app::actions::templates::STARTERS;
use app::models::{AccessLevel, Folder, FolderGrant, Page, Secret, Template, User};
use laravel::model::{create, update};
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

#[laravel::test]
async fn saving_a_page_as_a_template_leaves_its_secrets_behind(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let mut page = Page::factory().for_(Page::folder, &folder).create().await?;
    let secret = Secret::factory().for_(Secret::page, &page).create().await?;
    let editor = member_with(&folder, AccessLevel::Editor).await?;
    let body = format!(
        "# Stripe\n\nAPI key:\n\n{}\n\n- [ ] Rotate yearly\n",
        secrets::reference(&secret)
    );

    update!(page { body: body.as_str() }).await?;

    app.post(format!("/pages/{}/templates", page.id))
        .acting_as(&editor)
        .from(&format!("/pages/{}", page.id))
        .form([
            ("name", "Payment provider"),
            ("description", "Keys for a payment provider"),
        ])
        .await
        .assert_redirect_to(format!("/pages/{}", page.id));

    let template = Template::query()
        .filter(Template::name.eq("Payment provider"))
        .first_or_fail()
        .await?;
    let placeholder = secrets::placeholder(secret.kind, &secret.label);

    assert_eq!(template.name, "Payment provider");
    assert_eq!(template.created_by_id, Some(editor.id));
    assert_eq!(
        template.body,
        format!("# Stripe\n\nAPI key:\n\n{placeholder}\n\n- [ ] Rotate yearly\n")
    );
    assert!(!template.body.contains(&secret.id.to_string()));

    Ok(())
}

#[laravel::test]
async fn template_names_are_unique(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;
    let existing = Template::factory().create().await?;

    app.post(format!("/pages/{}/templates", page.id))
        .acting_as(&admin().await?)
        .from(&format!("/pages/{}", page.id))
        .form([("name", existing.name.as_str())])
        .await
        .assert_invalid_in("template", &["name"]);

    app.assert_database_count("templates", STARTERS.len() as u64 + 1).await;

    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_save_a_template(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;

    app.post(format!("/pages/{}/templates", page.id))
        .acting_as(&member_with(&folder, AccessLevel::Reader).await?)
        .form([("name", "Copied")])
        .await
        .assert_forbidden();

    app.assert_database_count("templates", STARTERS.len() as u64).await;

    Ok(())
}

#[laravel::test]
async fn the_starters_are_ordinary_templates(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let member = member_with(&folder, AccessLevel::Editor).await?;
    let runbook = Template::query()
        .filter(Template::name.eq("Runbook"))
        .first_or_fail()
        .await?;

    assert_eq!(Template::query().count().await?, STARTERS.len() as u64);
    assert_eq!(runbook.created_by_id, None);

    app.get("/templates")
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("templates/Index")
        .has_count("templates", STARTERS.len())
        .each("templates", |template| {
            template.equals("can_update", false).missing("body").etc()
        });

    app.put(format!("/templates/{}", runbook.id))
        .acting_as(&admin().await?)
        .json(json!({ "name": "Our runbook", "body": "Steps", "revision": 0 }))
        .await
        .assert_ok();
    app.delete(format!("/templates/{}", runbook.id))
        .acting_as(&admin().await?)
        .await
        .assert_redirect_to("/templates");

    app.assert_database_count("templates", STARTERS.len() as u64 - 1).await;

    Ok(())
}

#[laravel::test]
async fn a_new_template_starts_empty(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor(SECRET).create().await?;

    app.post("/templates")
        .acting_as(&user)
        .from("/templates")
        .form([("name", "Vendor logins"), ("description", "Portals we buy from")])
        .await;

    let template = Template::query()
        .filter(Template::name.eq("Vendor logins"))
        .first_or_fail()
        .await?;

    assert_eq!(template.body, "");
    assert_eq!(template.created_by_id, Some(user.id));
    app.assert_database_has(
        "audit_events",
        json!({ "action": "template_created", "actor_id": user.id, "subject_id": template.id.to_string() }),
    )
    .await;

    app.get("/templates")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("templates", STARTERS.len() + 1);

    Ok(())
}

#[laravel::test]
async fn templates_open_in_the_editor(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let author = member_with(&folder, AccessLevel::Editor).await?;
    let template = Template::factory().for_(Template::created_by, &author).create().await?;
    let url = format!("/templates/{}", template.id);

    app.get(&url)
        .acting_as(&author)
        .await
        .assert_inertia()
        .component("templates/Show")
        .equals("template.body", template.body.as_str())
        .equals("template.revision", 0)
        .equals("template.created_by", author.name.as_str())
        .equals("can.update", true);

    app.get(&url)
        .acting_as(&member_with(&folder, AccessLevel::Reader).await?)
        .await
        .assert_inertia()
        .equals("can.update", false)
        .equals("can.delete", false);

    Ok(())
}

#[laravel::test]
async fn the_editor_saves_a_template_as_you_type(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let author = member_with(&folder, AccessLevel::Editor).await?;
    let template = Template::factory().for_(Template::created_by, &author).create().await?;
    let url = format!("/templates/{}", template.id);
    let body = "# Vendor\n\n{{secret \"Password\"}}\n";

    app.put(&url)
        .acting_as(&author)
        .json(json!({ "name": template.name, "description": "For vendors", "body": body, "revision": 0 }))
        .await
        .assert_ok()
        .assert_json(json!({ "revision": 1 }));

    app.put(&url)
        .acting_as(&author)
        .json(json!({ "name": "Stale", "body": "old copy", "revision": 0 }))
        .await
        .assert_status(409);

    app.put(&url)
        .acting_as(&member_with(&folder, AccessLevel::Manager).await?)
        .json(json!({ "name": "Taken over", "body": "", "revision": 1 }))
        .await
        .assert_forbidden();

    app.assert_database_has(
        "templates",
        json!({ "id": template.id, "description": "For vendors", "body": body, "revision": 1 }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "template_updated", "actor_id": author.id, "subject_id": template.id.to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn templates_hold_placeholders_not_secrets(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;
    let secret = Secret::factory().for_(Secret::page, &page).create().await?;
    let template = Template::factory().create().await?;
    let other = Template::factory().create().await?;
    let url = format!("/templates/{}", template.id);

    app.put(&url)
        .acting_as(&admin().await?)
        .json(json!({
            "name": template.name,
            "body": format!("Key:\n\n{}\n", secrets::reference(&secret)),
            "revision": 0,
        }))
        .await
        .assert_status(422);

    app.put(&url)
        .acting_as(&admin().await?)
        .json(json!({ "name": other.name, "body": "", "revision": 0 }))
        .await
        .assert_status(422);

    app.assert_database_has("templates", json!({ "id": template.id, "revision": 0 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn only_the_author_or_an_admin_deletes_a_template(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let author = member_with(&folder, AccessLevel::Editor).await?;
    let someone_else = member_with(&folder, AccessLevel::Manager).await?;
    let mine = Template::factory().for_(Template::created_by, &author).create().await?;
    let also_mine = Template::factory().for_(Template::created_by, &author).create().await?;

    app.delete(format!("/templates/{}", mine.id))
        .acting_as(&someone_else)
        .await
        .assert_forbidden();
    app.delete(format!("/templates/{}", mine.id))
        .acting_as(&author)
        .await
        .assert_redirect_to("/templates");
    app.delete(format!("/templates/{}", also_mine.id))
        .acting_as(&admin().await?)
        .await
        .assert_redirect_to("/templates");

    app.assert_database_count("templates", STARTERS.len() as u64).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "template_deleted", "actor_id": author.id, "subject_id": mine.id.to_string() }),
    )
    .await;

    Ok(())
}
