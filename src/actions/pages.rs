use laravel::model::create;

use crate::models::{Folder, Page, User};

pub async fn create(folder: &Folder, title: &str, body: &str, author: &User) -> laravel::Result<Page> {
    create!(Page {
        folder,
        title,
        body,
        created_by_id: author.id,
        updated_by_id: author.id,
    })
    .await
}
