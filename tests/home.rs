use app::models::{AccessLevel, Folder, FolderGrant, Page, Secret, Star, User};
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

#[laravel::test]
async fn home_lists_the_pages_a_user_opened_and_the_secrets_they_revealed(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;
    let secret = Secret::factory().for_(Secret::page, &page).create().await?;

    app.get(format!("/pages/{}", page.id))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.post(format!("/secrets/{}/reveals", secret.id))
        .acting_as(&reader)
        .json(json!({}))
        .await
        .assert_ok();

    app.get("/")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("Home")
        .has_count("recent", 1)
        .equals("recent.0.title", page.title.as_str())
        .equals("recent.0.is_edit", false)
        .has_count("revealed", 1)
        .equals("revealed.0.secret", secret.label.as_str())
        .equals("revealed.0.page.title", page.title.as_str());

    // Another member's visits and reveals stay their own.
    app.get("/")
        .acting_as(&member_with(&folder, AccessLevel::Reader).await?)
        .await
        .assert_inertia()
        .has_count("recent", 0)
        .has_count("revealed", 0);

    Ok(())
}

#[laravel::test]
async fn a_starred_page_shows_on_home_until_it_is_unstarred(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;
    let page = Page::factory().for_(Page::folder, &folder).create().await?;

    let starred = app
        .post(format!("/pages/{}/stars", page.id))
        .acting_as(&reader)
        .json(json!({}))
        .await;
    starred.assert_ok();
    let star_id = starred.json()["id"].as_u64().unwrap();

    app.get("/")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("starred", 1)
        .equals("starred.0.title", page.title.as_str());

    // Nobody takes away someone else's star.
    app.delete(format!("/stars/{star_id}"))
        .acting_as(&member_with(&folder, AccessLevel::Reader).await?)
        .await
        .assert_not_found();

    app.delete(format!("/stars/{star_id}"))
        .acting_as(&reader)
        .await
        .assert_no_content();
    assert_eq!(Star::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn search_finds_pages_by_title_and_by_their_secrets_labels(app: Application) -> laravel::Result<()> {
    let folder = Folder::factory().create().await?;
    let hidden = Folder::factory().create().await?;
    let reader = member_with(&folder, AccessLevel::Reader).await?;
    let postgres = Page::factory()
        .for_(Page::folder, &folder)
        .state(|page, _| page.title("Production Postgres"))
        .create()
        .await?;
    let stripe = Page::factory()
        .for_(Page::folder, &folder)
        .state(|page, _| page.title("Stripe"))
        .create()
        .await?;
    Secret::factory()
        .for_(Secret::page, &stripe)
        .state(|secret, _| secret.label("Live API key").value("postgres-is-not-here"))
        .create()
        .await?;
    Page::factory()
        .for_(Page::folder, &hidden)
        .state(|page, _| page.title("Postgres in a folder nobody shared"))
        .create()
        .await?;

    let found = app.get("/search?q=postgres").acting_as(&reader).await.json();
    let titles: Vec<&str> = found["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|page| page["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Production Postgres"]);
    assert_eq!(found["pages"][0]["id"], postgres.id.to_string());

    // Labels are searched, values never are.
    let found = app.get("/search?q=api%20key").acting_as(&reader).await.json();
    assert_eq!(found["pages"][0]["title"], "Stripe");

    let found = app.get("/search?q=not-here").acting_as(&reader).await.json();
    assert_eq!(found["pages"].as_array().unwrap().len(), 0);

    Ok(())
}

#[laravel::test]
async fn shared_folders_count_the_pages_inside_them(app: Application) -> laravel::Result<()> {
    let infrastructure = Folder::factory().create().await?;
    let aws = Folder::factory().child_of(&infrastructure).create().await?;
    let elsewhere = Folder::factory().create().await?;
    Page::factory().for_(Page::folder, &infrastructure).create().await?;
    Page::factory().for_(Page::folder, &aws).count(2).create().await?;
    Page::factory().for_(Page::folder, &elsewhere).create().await?;
    let mut trashed = Page::factory().for_(Page::folder, &aws).create().await?;
    laravel::model::update!(trashed {
        deleted_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.get("/")
        .acting_as(&member_with(&infrastructure, AccessLevel::Reader).await?)
        .await
        .assert_inertia()
        .has_count("shared", 1)
        .equals("shared.0.name", infrastructure.name.as_str())
        .equals("shared.0.level", "reader")
        .equals("shared.0.pages", 3);

    Ok(())
}
