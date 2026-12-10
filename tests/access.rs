use app::actions::folders;
use app::models::{AccessLevel, Folder, FolderGrant, User};
use laravel::model::create;
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

async fn admin() -> laravel::Result<User> {
    User::factory().admin().with_two_factor(SECRET).create().await
}

async fn member() -> laravel::Result<User> {
    User::factory().with_two_factor(SECRET).create().await
}

async fn grant(folder: &Folder, user: &User, level: AccessLevel) -> laravel::Result<FolderGrant> {
    create!(FolderGrant {
        folder_id: folder.id,
        user_id: user.id,
        level
    })
    .await
}

async fn named(name: &str, parent: Option<&Folder>) -> laravel::Result<Folder> {
    folders::create(parent, name).await
}

#[laravel::test]
async fn home_lists_the_folders_shared_with_a_user(app: Application) -> laravel::Result<()> {
    named("Billing", None).await?;
    let infrastructure = named("Infrastructure", None).await?;
    let aws = named("AWS", Some(&infrastructure)).await?;
    let member = member().await?;

    grant(&aws, &member, AccessLevel::Reader).await?;

    app.get("/")
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .component("Home")
        .has_count("shared", 2)
        .equals("shared.0.name", "Billing")
        .equals("shared.1.name", "Infrastructure");

    // A member's tree starts where their access does.
    app.get("/")
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("shared", 1)
        .equals("shared.0.name", "AWS")
        .equals("shared.0.level", "reader");

    Ok(())
}

#[laravel::test]
async fn home_explains_an_empty_wiki(app: Application) -> laravel::Result<()> {
    named("Billing", None).await?;

    // A member without any grant sees nothing yet, and can't create a root folder either.
    app.get("/")
        .acting_as(&member().await?)
        .await
        .assert_inertia()
        .component("Home")
        .has_count("shared", 0)
        .has_count("recent", 0)
        .has_count("folders", 0);

    Ok(())
}

#[laravel::test]
async fn the_navigation_lists_only_folders_a_user_can_open(app: Application) -> laravel::Result<()> {
    let company = named("Company", None).await?;
    let infrastructure = named("Infrastructure", Some(&company)).await?;
    let aws = named("AWS", Some(&infrastructure)).await?;
    named("Billing", None).await?;
    let member = member().await?;

    grant(&infrastructure, &member, AccessLevel::Reader).await?;

    app.get(format!("/folders/{}", aws.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("folders", 2)
        .equals("folders.0.name", "Infrastructure")
        .equals("folders.1.name", "AWS")
        .each("folders", |folder| {
            folder
                .has("id")
                .has("name")
                .has("parent_id")
                .has("more_pages")
                .equals("access", "reader")
        });

    app.get(format!("/folders/{}", aws.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .has_count("folders", 4);

    Ok(())
}

#[laravel::test]
async fn the_navigation_stays_empty_until_two_factor_is_set_up(app: Application) -> laravel::Result<()> {
    named("Company", None).await?;
    let newcomer = User::factory().admin().create().await?;

    app.get("/two-factor/enroll")
        .acting_as(&newcomer)
        .await
        .assert_inertia()
        .has_count("folders", 0);

    Ok(())
}

#[laravel::test]
async fn managers_see_who_can_open_a_folder(app: Application) -> laravel::Result<()> {
    let company = named("Company", None).await?;
    let team = named("Team", Some(&company)).await?;
    admin().await?;
    let manager = member().await?;
    let reader = member().await?;
    let newcomer = member().await?;

    grant(&team, &manager, AccessLevel::Manager).await?;
    grant(&company, &reader, AccessLevel::Reader).await?;

    app.get(format!("/folders/{}", team.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("can.manage_access", true)
        .has_count("access.grants", 1)
        .equals("access.grants.0.user.email", manager.email.as_str())
        .equals("access.grants.0.level", "manager")
        .has_count("access.inherited", 1)
        .equals("access.inherited.0.user.email", reader.email.as_str())
        .equals("access.inherited.0.from", "Company")
        // The reader could still be raised here; admins never need a grant.
        .has_count("access.candidates", 2)
        .contains(
            "access.candidates",
            json!({ "id": newcomer.id, "name": newcomer.name, "email": newcomer.email }),
        );

    app.get(format!("/folders/{}", team.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("can.manage_access", false)
        .equals("access", json!(null));

    Ok(())
}

#[laravel::test]
async fn a_manager_can_grant_and_change_access(app: Application) -> laravel::Result<()> {
    let folder = named("Team", None).await?;
    let manager = member().await?;
    let colleague = member().await?;
    let user_id = colleague.id.to_string();

    grant(&folder, &manager, AccessLevel::Manager).await?;

    app.post(format!("/folders/{}/grants", folder.id))
        .acting_as(&manager)
        .form([("user_id", user_id.as_str()), ("level", "reader")])
        .await
        .assert_redirect_to(format!("/folders/{}", folder.id));

    assert_eq!(folder.access_for(&colleague).await?, Some(AccessLevel::Reader));

    app.post(format!("/folders/{}/grants", folder.id))
        .acting_as(&manager)
        .form([("user_id", user_id.as_str()), ("level", "editor")])
        .await
        .assert_redirect();

    assert_eq!(folder.access_for(&colleague).await?, Some(AccessLevel::Editor));
    app.assert_database_count("folder_grants", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_manager_can_remove_access(app: Application) -> laravel::Result<()> {
    let folder = named("Team", None).await?;
    let manager = member().await?;
    let colleague = member().await?;

    grant(&folder, &manager, AccessLevel::Manager).await?;
    let granted = grant(&folder, &colleague, AccessLevel::Editor).await?;

    app.delete(format!("/grants/{}", granted.id))
        .acting_as(&manager)
        .await
        .assert_redirect_to(format!("/folders/{}", folder.id));

    assert_eq!(folder.access_for(&colleague).await?, None);

    Ok(())
}

#[laravel::test]
async fn managing_access_carries_down_from_a_parent(app: Application) -> laravel::Result<()> {
    let company = named("Company", None).await?;
    let team = named("Team", Some(&company)).await?;
    let manager = member().await?;
    let colleague = member().await?;

    grant(&company, &manager, AccessLevel::Manager).await?;

    app.post(format!("/folders/{}/grants", team.id))
        .acting_as(&manager)
        .form([("user_id", colleague.id.to_string().as_str()), ("level", "reader")])
        .await
        .assert_redirect();

    assert_eq!(team.access_for(&colleague).await?, Some(AccessLevel::Reader));
    assert_eq!(company.access_for(&colleague).await?, None);

    Ok(())
}

#[laravel::test]
async fn editors_cannot_change_access(app: Application) -> laravel::Result<()> {
    let folder = named("Team", None).await?;
    let editor = member().await?;
    let colleague = member().await?;

    grant(&folder, &editor, AccessLevel::Editor).await?;
    let granted = grant(&folder, &colleague, AccessLevel::Reader).await?;

    app.post(format!("/folders/{}/grants", folder.id))
        .acting_as(&editor)
        .form([("user_id", editor.id.to_string().as_str()), ("level", "manager")])
        .await
        .assert_forbidden();
    app.delete(format!("/grants/{}", granted.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();

    assert_eq!(folder.access_for(&editor).await?, Some(AccessLevel::Editor));
    app.assert_database_count("folder_grants", 2).await;

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_reach_a_folders_access(app: Application) -> laravel::Result<()> {
    let folder = named("Team", None).await?;
    let elsewhere = named("Elsewhere", None).await?;
    let outsider = member().await?;
    let colleague = member().await?;

    grant(&elsewhere, &outsider, AccessLevel::Manager).await?;
    let granted = grant(&folder, &colleague, AccessLevel::Reader).await?;

    app.post(format!("/folders/{}/grants", folder.id))
        .acting_as(&outsider)
        .form([("user_id", outsider.id.to_string().as_str()), ("level", "manager")])
        .await
        .assert_not_found();
    app.delete(format!("/grants/{}", granted.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.assert_database_count("folder_grants", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_grant_needs_a_real_user_and_level(app: Application) -> laravel::Result<()> {
    let folder = named("Team", None).await?;
    let admin = admin().await?;
    let url = format!("/folders/{}", folder.id);

    app.post(format!("{url}/grants"))
        .acting_as(&admin)
        .from(&url)
        .form([("user_id", "999999"), ("level", "reader")])
        .await
        .assert_redirect_back_with_errors(&["user_id"]);

    app.post(format!("{url}/grants"))
        .acting_as(&admin)
        .from(&url)
        .form([("user_id", admin.id.to_string().as_str()), ("level", "owner")])
        .await
        .assert_redirect_back_with_errors(&["level"]);

    app.assert_database_count("folder_grants", 0).await;

    Ok(())
}
