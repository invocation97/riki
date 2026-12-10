use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::templates;
use crate::http::handlers::templates::record;
use crate::models::{AuditEventAction, Page, PagePolicy, Template, User};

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
    input: ValidRequest<NewTemplate>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    user.authorize(PagePolicy::update, &page).await?;

    let template = templates::save_from(&page, &form.name, form.description.as_deref(), &user).await?;
    record(&user, AuditEventAction::TemplateCreated, &template, &request).await?;

    inertia::flash(
        "toast",
        format!("Saved \u{201c}{}\u{201d} as a template.", template.name),
    )?;

    Ok(Redirect::back())
}
