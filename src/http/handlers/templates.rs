use laravel::head::{self, Head};
use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::actions::pages::PageError;
use crate::actions::{audit, templates};
use crate::models::{AuditEventAction, Template, TemplatePolicy, User};

#[laravel::input]
#[validate(authenticated, form = "template")]
pub struct NewTemplate {
    #[validate(required, max_length(255), unique(Template::name))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TemplateChanges {
    #[validate(required, max_length(255), unique(Template::name, ignore = route("template")))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
    #[validate(max_length(500000))]
    body: Option<String>,
    revision: i32,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let saved = Template::query().order_by(Template::name).get().await?;
    let authors = User::query().get().await?;

    let mut templates = Vec::with_capacity(saved.len());

    for template in &saved {
        let author = authors.iter().find(|author| Some(author.id) == template.created_by_id);

        templates.push(json!({
            "id": template.id,
            "name": template.name,
            "description": template.description,
            "created_by": author.map(|author| author.name.clone()),
            "placeholders": template.body.matches("{{secret \"").count() + template.body.matches("{{variable \"").count(),
            "can_update": user.can(TemplatePolicy::update, template).await?,
        }));
    }

    head::merge(Head::new().title("Templates"));

    Ok(inertia::render("templates/Index", props! { templates }))
}

/// Starts an empty template and opens it in the editor.
pub async fn store(user: Authenticated<User>, input: ValidRequest<NewTemplate>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let template = templates::create(&form.name, form.description.as_deref(), "", &user).await?;

    record(&user, AuditEventAction::TemplateCreated, &template, &request).await?;

    Ok(redirect!(show, &template))
}

pub async fn show(user: Authenticated<User>, template: Template) -> laravel::Result<Page> {
    let author = match template.created_by_id {
        Some(id) => User::find(id).await?,
        None => None,
    };

    head::merge(Head::new().title(&template.name));

    Ok(inertia::render(
        "templates/Show",
        props! {
            template => json!({
                "id": template.id,
                "name": template.name,
                "description": template.description,
                "body": template.body,
                "revision": template.revision,
                "updated_at": template.updated_at,
                "created_by": author.map(|author| author.name),
            }),
            can => json!({
                "update": user.can(TemplatePolicy::update, &template).await?,
                "delete": user.can(TemplatePolicy::delete, &template).await?,
            }),
        },
    ))
}

/// The editor saves here as you type, the same way it saves pages.
pub async fn update(
    user: Authenticated<User>,
    mut template: Template,
    input: ValidRequest<TemplateChanges>,
) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    user.authorize(TemplatePolicy::update, &template).await?;

    let body = form.body.as_deref().unwrap_or_default();

    if templates::holds_secret(body) {
        invalid!(body => "Templates can't hold secret values. Use a placeholder from the / menu instead.");
    }

    match templates::save(
        &mut template,
        form.revision,
        &form.name,
        form.description.as_deref(),
        body,
    )
    .await
    {
        Err(error) if error.is::<PageError>() => Ok((
            StatusCode::CONFLICT,
            Json(json!({ "message": error.to_string(), "updated_by": null })),
        )
            .into_response()),
        Err(error) => Err(error),
        Ok(()) => {
            record(&user, AuditEventAction::TemplateUpdated, &template, &request).await?;

            Ok(Json(json!({ "revision": template.revision, "updated_at": template.updated_at })).into_response())
        }
    }
}

pub async fn destroy(user: Authenticated<User>, template: Template, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TemplatePolicy::delete, &template).await?;

    record(&user, AuditEventAction::TemplateDeleted, &template, &request).await?;
    template.delete().await?;

    inertia::flash("toast", "Template deleted.")?;

    Ok(redirect!(index))
}

pub(crate) async fn record(
    user: &User,
    action: AuditEventAction,
    template: &Template,
    request: &Request,
) -> laravel::Result<()> {
    audit::record(
        user,
        action,
        ("template", template.id.to_string()),
        json!({ "name": template.name }),
        Some(request.ip()),
    )
    .await?;

    Ok(())
}
