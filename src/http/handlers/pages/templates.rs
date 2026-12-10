use laravel::inertia;
use laravel::prelude::*;

use crate::actions::templates;
use crate::models::{Page, PagePolicy, Template, User};

#[laravel::input]
#[validate(authenticated, form = "template")]
pub struct NewTemplate {
    #[validate(required, max_length(255), unique(Template::name))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    page: Page,
    Valid(form): Valid<NewTemplate>,
) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::update, &page).await?;

    let template = templates::save_from(&page, &form.name, form.description.as_deref(), &user).await?;

    inertia::flash(
        "toast",
        format!("Saved \u{201c}{}\u{201d} as a template.", template.name),
    )?;

    Ok(Redirect::back())
}
