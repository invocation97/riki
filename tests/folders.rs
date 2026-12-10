use app::actions::folders::{self, MAX_DEPTH, TreeError};
use app::models::{AccessLevel, Folder, FolderGrant, FolderPolicy, Page, Secret, User};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";
const UNKNOWN_ID: &str = "018f0000-0000-7000-8000-000000000000";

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

async fn nested_to_max_depth() -> laravel::Result<Folder> {
    let mut folder = folders::create(None, "Level 0").await?;

    for level in 1..=MAX_DEPTH {
        folder = folders::create(Some(&folder), &format!("Level {level}")).await?;
    }

    Ok(folder)
}

#[laravel::test]
async fn a_child_folder_extends_its_parents_path(_app: Application) -> laravel::Result<()> {
    let root = folders::create(None, "Infrastructure").await?;
    let child = folders::create(Some(&root), "AWS").await?;

    assert_eq!(child.depth, 1);
    assert_eq!(child.path, format!("/{}/", root.id));
    assert_eq!(child.ancestor_ids(), vec![root.id]);

    Ok(())
}

#[laravel::test]
async fn folders_nest_up_to_max_depth(_app: Application) -> laravel::Result<()> {
    let deepest = nested_to_max_depth().await?;

    let error = folders::create(Some(&deepest), "Too deep").await.unwrap_err();

    assert!(matches!(
        error.downcast_ref::<TreeError>(),
        Some(TreeError::TooDeep { .. })
    ));

    Ok(())
}

#[laravel::test]
async fn sibling_folders_need_different_names(_app: Application) -> laravel::Result<()> {
    let infrastructure = folders::create(None, "Infrastructure").await?;
    let billing = folders::create(None, "Billing").await?;
    folders::create(Some(&infrastructure), "AWS").await?;

    let error = folders::create(Some(&infrastructure), "AWS").await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<TreeError>(),
        Some(TreeError::NameTaken { .. })
    ));

    let error = folders::create(None, "Billing").await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<TreeError>(),
        Some(TreeError::NameTaken { .. })
    ));

    folders::create(Some(&billing), "AWS").await?;

    Ok(())
}

#[laravel::test]
async fn the_database_rejects_root_folders_with_the_same_name(_app: Application) -> laravel::Result<()> {
    Folder::factory()
        .state(|folder, _| folder.name("Billing"))
        .create()
        .await?;

    let error = Folder::factory()
        .state(|folder, _| folder.name("Billing"))
        .create()
        .await
        .unwrap_err();

    assert!(db::is_unique_violation(&error));

    Ok(())
}

#[laravel::test]
async fn the_database_rejects_subfolders_with_the_same_name(_app: Application) -> laravel::Result<()> {
    let parent = Folder::factory().create().await?;
    Folder::factory()
        .child_of(&parent)
        .state(|folder, _| folder.name("AWS"))
        .create()
        .await?;

    let error = Folder::factory()
        .child_of(&parent)
        .state(|folder, _| folder.name("AWS"))
        .create()
        .await
        .unwrap_err();

    assert!(db::is_unique_violation(&error));

    Ok(())
}

#[laravel::test]
async fn a_grant_on_a_folder_covers_its_subfolders(_app: Application) -> laravel::Result<()> {
    let root = Folder::factory().create().await?;
    let child = Folder::factory().child_of(&root).create().await?;
    let other = Folder::factory().create().await?;
    let user = User::factory().create().await?;

    grant(&root, &user, AccessLevel::Editor).await?;

    assert_eq!(child.access_for(&user).await?, Some(AccessLevel::Editor));
    assert_eq!(other.access_for(&user).await?, None);
    assert!(user.can(FolderPolicy::view, &child).await?);
    assert!(!user.can(FolderPolicy::create_child, &child).await?);

    Ok(())
}

#[laravel::test]
async fn the_highest_grant_on_the_way_down_wins(_app: Application) -> laravel::Result<()> {
    let root = Folder::factory().create().await?;
    let child = Folder::factory().child_of(&root).create().await?;
    let user = User::factory().create().await?;

    grant(&root, &user, AccessLevel::Reader).await?;
    grant(&child, &user, AccessLevel::Manager).await?;

    assert_eq!(root.access_for(&user).await?, Some(AccessLevel::Reader));
    assert_eq!(child.access_for(&user).await?, Some(AccessLevel::Manager));

    Ok(())
}

#[laravel::test]
async fn admins_need_no_grants(_app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    assert!(admin.can(FolderPolicy::view, &folder).await?);
    assert!(admin.can(FolderPolicy::create_child, &folder).await?);
    assert!(admin.can(FolderPolicy::create, ()).await?);

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;

    app.get(format!("/folders/{}", folder.id))
        .await
        .assert_redirect_to("/login");
    app.post("/folders")
        .form([("name", "Infrastructure")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_root_folder(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/folders")
        .acting_as(&admin().await?)
        .form([("name", "Infrastructure")])
        .await;

    let folder = Folder::first_where(Folder::name.eq("Infrastructure"))
        .await?
        .expect("folder");

    response.assert_redirect_to(format!("/folders/{}", folder.id));
    assert_eq!(folder.depth, 0);
    assert_eq!(folder.path, "/");

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_create_a_root_folder(app: Application) -> laravel::Result<()> {
    app.post("/folders")
        .acting_as(&member().await?)
        .form([("name", "Infrastructure")])
        .await
        .assert_forbidden();

    app.assert_database_count("folders", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_folder_is_hidden_from_members_without_access(app: Application) -> laravel::Result<()> {
    let parent = Folder::factory().create().await?;
    let parent_id = parent.id.to_string();
    let member = member().await?;

    app.get(format!("/folders/{parent_id}"))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.post("/folders")
        .acting_as(&member)
        .form([("name", "AWS"), ("parent_id", parent_id.as_str())])
        .await
        .assert_not_found();

    app.assert_database_count("folders", 1).await;

    Ok(())
}

#[laravel::test]
async fn adding_a_subfolder_needs_manager_access(app: Application) -> laravel::Result<()> {
    let parent = Folder::factory().create().await?;
    let parent_id = parent.id.to_string();
    let editor = member().await?;
    let manager = member().await?;

    grant(&parent, &editor, AccessLevel::Editor).await?;
    grant(&parent, &manager, AccessLevel::Manager).await?;

    app.post("/folders")
        .acting_as(&editor)
        .form([("name", "AWS"), ("parent_id", parent_id.as_str())])
        .await
        .assert_forbidden();
    app.assert_database_count("folders", 1).await;

    app.post("/folders")
        .acting_as(&manager)
        .form([("name", "AWS"), ("parent_id", parent_id.as_str())])
        .await
        .assert_redirect();
    app.assert_database_has("folders", json!({ "name": "AWS", "parent_id": parent_id, "depth": 1 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn manager_access_reaches_folders_further_down(app: Application) -> laravel::Result<()> {
    let root = Folder::factory().create().await?;
    let child = Folder::factory().child_of(&root).create().await?;
    let child_id = child.id.to_string();
    let manager = member().await?;

    grant(&root, &manager, AccessLevel::Manager).await?;

    app.post("/folders")
        .acting_as(&manager)
        .form([("name", "Production"), ("parent_id", child_id.as_str())])
        .await
        .assert_redirect();
    app.assert_database_has(
        "folders",
        json!({ "name": "Production", "parent_id": child_id, "depth": 2 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_folder_needs_a_name(app: Application) -> laravel::Result<()> {
    app.post("/folders")
        .acting_as(&admin().await?)
        .from("/")
        .form([("name", "   ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_count("folders", 0).await;

    Ok(())
}

#[laravel::test]
async fn nesting_too_deep_is_a_form_error(app: Application) -> laravel::Result<()> {
    let deepest = nested_to_max_depth().await?;
    let deepest_id = deepest.id.to_string();

    app.post("/folders")
        .acting_as(&admin().await?)
        .from("/")
        .form([("name", "Too deep"), ("parent_id", deepest_id.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn a_duplicate_name_is_a_form_error(app: Application) -> laravel::Result<()> {
    folders::create(None, "Infrastructure").await?;

    app.post("/folders")
        .acting_as(&admin().await?)
        .from("/")
        .form([("name", "Infrastructure")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_count("folders", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_parent_is_not_found(app: Application) -> laravel::Result<()> {
    app.post("/folders")
        .acting_as(&admin().await?)
        .form([("name", "AWS"), ("parent_id", UNKNOWN_ID)])
        .await
        .assert_not_found();

    app.get(format!("/folders/{UNKNOWN_ID}"))
        .acting_as(&admin().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_malformed_folder_id_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/folders/not-a-uuid")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post("/folders")
        .acting_as(&admin)
        .from("/")
        .form([("name", "AWS"), ("parent_id", "not-a-uuid")])
        .await
        .assert_redirect_back_with_errors(&["parent_id"]);

    Ok(())
}

#[laravel::test]
async fn a_folder_page_lists_its_subfolders_and_pages(app: Application) -> laravel::Result<()> {
    let folder = folders::create(None, "Infrastructure").await?;
    let reader = member().await?;

    folders::create(Some(&folder), "Staging").await?;
    folders::create(Some(&folder), "Production").await?;
    Page::factory().for_(Page::folder, &folder).create().await?;
    Page::factory().create().await?;
    grant(&folder, &reader, AccessLevel::Reader).await?;

    app.get(format!("/folders/{}", folder.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("folders/Show")
        .equals("folder.name", "Infrastructure")
        .has_count("children", 2)
        .equals("children.0.name", "Production")
        .equals("children.1.name", "Staging")
        .has_count("pages", 1)
        .each("pages", |page| {
            page.has("id")
                .has("title")
                .has("secrets")
                .has("updated_at")
                .has("updated_by")
                .missing("body")
        });

    Ok(())
}

#[laravel::test]
async fn a_folder_page_shows_the_way_back_up(app: Application) -> laravel::Result<()> {
    let company = folders::create(None, "Company").await?;
    let infrastructure = folders::create(Some(&company), "Infrastructure").await?;
    let aws = folders::create(Some(&infrastructure), "AWS").await?;
    let member = member().await?;

    grant(&infrastructure, &member, AccessLevel::Reader).await?;

    app.get(format!("/folders/{}", aws.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .has_count("ancestors", 2)
        .equals("ancestors.0.name", "Company")
        .equals("ancestors.1.name", "Infrastructure");

    // The member's access starts at Infrastructure, so Company stays out of their breadcrumbs.
    app.get(format!("/folders/{}", aws.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("ancestors", 1)
        .equals("ancestors.0.name", "Infrastructure");

    app.get(format!("/folders/{}", company.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .has_count("ancestors", 0);

    Ok(())
}

#[laravel::test]
async fn a_folder_page_says_what_the_user_may_add(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let url = format!("/folders/{}", folder.id);

    for (level, create_page, create_folder) in [
        (AccessLevel::Reader, false, false),
        (AccessLevel::Editor, true, false),
        (AccessLevel::Manager, true, true),
    ] {
        let member = member().await?;
        grant(&folder, &member, level).await?;

        app.get(&url)
            .acting_as(&member)
            .await
            .assert_inertia()
            .equals("can.create_page", create_page)
            .equals("can.create_folder", create_folder);
    }

    app.get(&url)
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("can.create_page", true)
        .equals("can.create_folder", true);

    Ok(())
}

#[laravel::test]
async fn a_manager_renames_a_folder(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let manager = member().await?;
    let editor = member().await?;
    grant(&folder, &manager, AccessLevel::Manager).await?;
    grant(&folder, &editor, AccessLevel::Editor).await?;
    let url = format!("/folders/{}", folder.id);

    app.put(&url)
        .acting_as(&editor)
        .form([("name", "Renamed")])
        .await
        .assert_forbidden();
    app.put(&url)
        .acting_as(&manager)
        .form([("name", "Renamed")])
        .await
        .assert_redirect_to(&url);

    app.assert_database_has("folders", json!({ "id": folder.id, "name": "Renamed" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_rename_cannot_take_a_siblings_name(app: Application) -> laravel::Result<()> {
    let parent = folders::create(None, "Infrastructure").await?;
    folders::create(Some(&parent), "AWS").await?;
    let gcp = folders::create(Some(&parent), "GCP").await?;
    let url = format!("/folders/{}", gcp.id);

    app.put(&url)
        .acting_as(&admin().await?)
        .from(&url)
        .form([("name", "AWS")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    // Keeping the current name is not a clash with itself.
    app.put(&url)
        .acting_as(&admin().await?)
        .form([("name", "GCP")])
        .await
        .assert_redirect_to(&url);

    Ok(())
}

#[laravel::test]
async fn only_an_empty_folder_can_be_deleted(app: Application) -> laravel::Result<()> {
    let parent = folders::create(None, "Infrastructure").await?;
    let full = folders::create(Some(&parent), "AWS").await?;
    let empty = folders::create(Some(&parent), "Old").await?;
    Page::factory().for_(Page::folder, &full).create().await?;
    let admin = admin().await?;

    app.get(format!("/folders/{}", full.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can.update", true)
        .equals("can.delete", false);

    app.delete(format!("/folders/{}", full.id))
        .acting_as(&admin)
        .from(&format!("/folders/{}", full.id))
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.delete(format!("/folders/{}", empty.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/folders/{}", parent.id));

    app.assert_database_has("folders", json!({ "id": full.id })).await;
    app.assert_database_missing("folders", json!({ "id": empty.id })).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_folder_needs_manager_access(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let editor = member().await?;
    grant(&folder, &editor, AccessLevel::Editor).await?;

    app.delete(format!("/folders/{}", folder.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();

    app.assert_database_has("folders", json!({ "id": folder.id })).await;

    Ok(())
}

#[laravel::test]
async fn the_navigation_lists_a_few_pages_of_each_visible_folder(app: Application) -> laravel::Result<()> {
    let shared = Folder::factory().create().await?;
    let hidden = Folder::factory().create().await?;
    let member = member().await?;
    grant(&shared, &member, AccessLevel::Reader).await?;

    for _ in 0..10 {
        Page::factory().for_(Page::folder, &shared).create().await?;
    }
    Page::factory().for_(Page::folder, &hidden).create().await?;

    app.get(format!("/folders/{}", shared.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("folders", 1)
        .equals("folders.0.more_pages", 2)
        .equals("folders.0.access", "reader")
        .has_count("nav_pages", 8)
        .equals("nav_pages.0.folder_id", shared.id.to_string().as_str())
        .missing("nav_pages.0.body");

    Ok(())
}

#[laravel::test]
async fn moving_a_folder_carries_everything_inside_along(app: Application) -> laravel::Result<()> {
    let infrastructure = folders::create(None, "Infrastructure").await?;
    let aws = folders::create(Some(&infrastructure), "AWS").await?;
    let production = folders::create(Some(&aws), "Production").await?;
    let clients = folders::create(None, "Clients").await?;
    let page = Page::factory().for_(Page::folder, &production).create().await?;

    app.post(format!("/folders/{}/moves", aws.id))
        .acting_as(&admin().await?)
        .from(&format!("/folders/{}", aws.id))
        .form([("parent_id", clients.id.to_string().as_str())])
        .await
        .assert_redirect_to(format!("/folders/{}", aws.id));

    let aws = Folder::find_or_fail(aws.id).await?;
    let production = Folder::find_or_fail(production.id).await?;

    assert_eq!(aws.parent_id, Some(clients.id));
    assert_eq!(
        (aws.depth, aws.path.as_str()),
        (1, format!("/{}/", clients.id).as_str())
    );
    assert_eq!(production.depth, 2);
    assert_eq!(production.path, format!("/{}/{}/", clients.id, aws.id));
    assert_eq!(Page::find_or_fail(page.id).await?.folder_id, production.id);

    app.post(format!("/folders/{}/moves", aws.id))
        .acting_as(&admin().await?)
        .from("/")
        .form([("parent_id", "")])
        .await
        .assert_redirect_to("/");

    let production = Folder::find_or_fail(production.id).await?;

    assert_eq!(Folder::find_or_fail(aws.id).await?.parent_id, None);
    assert_eq!((production.depth, production.path), (1, format!("/{}/", aws.id)));

    Ok(())
}

#[laravel::test]
async fn a_folder_cannot_move_inside_itself_or_too_deep(app: Application) -> laravel::Result<()> {
    let infrastructure = folders::create(None, "Infrastructure").await?;
    let aws = folders::create(Some(&infrastructure), "AWS").await?;
    let deepest = nested_to_max_depth().await?;
    let admin = admin().await?;

    for target in [&infrastructure, &aws, &deepest] {
        app.post(format!("/folders/{}/moves", infrastructure.id))
            .acting_as(&admin)
            .from("/")
            .form([("parent_id", target.id.to_string().as_str())])
            .await
            .assert_redirect_back_with_errors(&["parent_id"]);
    }

    assert_eq!(Folder::find_or_fail(infrastructure.id).await?.parent_id, None);

    Ok(())
}

#[laravel::test]
async fn a_moved_folder_cannot_take_a_siblings_name(app: Application) -> laravel::Result<()> {
    let clients = folders::create(None, "Clients").await?;
    folders::create(Some(&clients), "AWS").await?;
    let aws = folders::create(None, "AWS").await?;

    app.post(format!("/folders/{}/moves", aws.id))
        .acting_as(&admin().await?)
        .from("/")
        .form([("parent_id", clients.id.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["parent_id"]);

    Ok(())
}

#[laravel::test]
async fn moving_a_folder_needs_manager_access_at_both_ends(app: Application) -> laravel::Result<()> {
    let shared = folders::create(None, "Shared").await?;
    let team = folders::create(None, "Team").await?;
    let notes = folders::create(Some(&shared), "Notes").await?;
    let manager = member().await?;
    grant(&shared, &manager, AccessLevel::Manager).await?;
    let mut on_team = grant(&team, &manager, AccessLevel::Editor).await?;

    app.post(format!("/folders/{}/moves", notes.id))
        .acting_as(&manager)
        .form([("parent_id", team.id.to_string().as_str())])
        .await
        .assert_forbidden();
    app.post(format!("/folders/{}/moves", notes.id))
        .acting_as(&manager)
        .form([("parent_id", "")])
        .await
        .assert_forbidden();

    update!(on_team {
        level: AccessLevel::Manager
    })
    .await?;

    app.post(format!("/folders/{}/moves", notes.id))
        .acting_as(&manager)
        .from("/")
        .form([("parent_id", team.id.to_string().as_str())])
        .await
        .assert_redirect_to("/");

    assert_eq!(Folder::find_or_fail(notes.id).await?.parent_id, Some(team.id));

    Ok(())
}

#[laravel::test]
async fn a_folder_names_everyone_who_can_open_it(app: Application) -> laravel::Result<()> {
    let company = folders::create(None, "Company").await?;
    let databases = folders::create(Some(&company), "Databases").await?;
    let admin = admin().await?;
    let inherited = member().await?;
    let direct = member().await?;
    let outsider = member().await?;

    grant(&company, &inherited, AccessLevel::Manager).await?;
    grant(&databases, &direct, AccessLevel::Reader).await?;

    let people = app
        .get(format!("/folders/{}/audience", databases.id))
        .acting_as(&direct)
        .await
        .json();
    let mut ids: Vec<u64> = people["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|person| person["id"].as_u64().unwrap())
        .collect();
    ids.sort();
    let mut expected = vec![admin.id, inherited.id, direct.id];
    expected.sort();
    assert_eq!(ids, expected);

    app.get(format!("/folders/{}", databases.id))
        .acting_as(&direct)
        .await
        .assert_inertia()
        .equals("audience.count", 3)
        .equals("audience.level", "reader");

    app.get(format!("/folders/{}/audience", databases.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn changes_to_folders_are_in_the_audit_log(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let company = folders::create(None, "Company").await?;

    app.post("/folders")
        .acting_as(&admin)
        .form([("name", "Infra"), ("parent_id", company.id.to_string().as_str())])
        .await
        .assert_redirect();
    let folder = Folder::first_where(Folder::name.eq("Infra")).await?.expect("folder");

    app.put(format!("/folders/{}", folder.id))
        .acting_as(&admin)
        .form([("name", "Infrastructure")])
        .await
        .assert_redirect();
    app.post(format!("/folders/{}/moves", folder.id))
        .acting_as(&admin)
        .from(&format!("/folders/{}", folder.id))
        .form([("parent_id", "")])
        .await
        .assert_redirect();
    app.delete(format!("/folders/{}", folder.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.get("/audit-events")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("events.data", 4)
        .equals("events.data.0.what", "Deleted folder")
        .equals("events.data.0.subject", "Infrastructure")
        .equals("events.data.1.what", "Moved folder")
        .equals("events.data.1.detail", "From Company to the top level")
        .equals("events.data.2.what", "Renamed folder")
        .equals("events.data.2.detail", "Was Infra")
        .equals("events.data.3.what", "Created folder")
        .equals("events.data.3.detail", "In Company");

    Ok(())
}

#[laravel::test]
async fn a_folder_counts_the_pages_inside_each_subfolder_and_each_pages_secrets(
    app: Application,
) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let child = Folder::factory()
        .child_of(&folder)
        .state(|child, _| child.name("A"))
        .create()
        .await?;
    let grandchild = Folder::factory().child_of(&child).create().await?;
    Folder::factory()
        .child_of(&folder)
        .state(|empty, _| empty.name("B"))
        .create()
        .await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;
    Page::factory().for_(Page::folder, &child).create().await?;
    Page::factory()
        .for_(Page::folder, &grandchild)
        .count(2)
        .create()
        .await?;
    let mut trashed = Page::factory().for_(Page::folder, &grandchild).create().await?;
    update!(trashed {
        deleted_at: Some(laravel::now().timestamp())
    })
    .await?;
    Secret::factory().for_(Secret::page, &page).count(2).create().await?;
    Secret::factory().for_(Secret::page, &page).variable().create().await?;

    app.get(format!("/folders/{}", folder.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("children.0.pages", 3)
        .equals("children.1.pages", 0)
        .has_count("pages", 1)
        // Variables aren't secrets, so they aren't counted.
        .equals("pages.0.secrets", 2);

    Ok(())
}
