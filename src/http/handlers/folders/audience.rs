use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Folder, FolderPolicy, User};

/// Who can open the folder, so moving something into it can say who gains or loses sight of it.
pub async fn index(user: Authenticated<User>, folder: Folder) -> laravel::Result<Json<Value>> {
    user.authorize(FolderPolicy::view, &folder).await?;

    let people = folder.audience().await?;

    Ok(Json(json!({
        "people": people.iter().map(|person| json!({ "id": person.id, "name": person.name })).collect::<Vec<_>>(),
    })))
}
