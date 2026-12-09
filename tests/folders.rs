use app::actions::folders::{self, MAX_DEPTH, TreeError};
use laravel::Application;

#[laravel::test]
async fn a_child_folder_extends_its_parents_path(_app: Application) -> laravel::Result<()> {
    let root = folders::create(None, "Infrastructure").await?;
    let child = folders::create(Some(&root), "AWS").await?;

    assert_eq!(child.depth, 1);
    assert_eq!(child.path, format!("/{}/", root.id));

    Ok(())
}

#[laravel::test]
async fn folders_nest_up_to_max_depth(_app: Application) -> laravel::Result<()> {
    let mut folder = folders::create(None, "Level 0").await?;

    for level in 1..=MAX_DEPTH {
        folder = folders::create(Some(&folder), &format!("Level {level}")).await?;
    }

    let error = folders::create(Some(&folder), "Too deep").await.unwrap_err();

    assert!(error.is::<TreeError>());

    Ok(())
}
