use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::invitations::{self, InvitationError};
use crate::http::handlers::two_factor_enrollments;
use crate::models::{Invitation, User};

#[laravel::input]
#[validate(anyone)]
pub struct NewMember {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create(Params(token): Params<String>) -> laravel::Result<Page> {
    let invitation = find(&token).await?;

    if let Err(problem) = invitations::ensure_usable(&invitation) {
        return Ok(unavailable(&problem));
    }

    head::merge(Head::new().title("Accept your invitation"));

    Ok(inertia::render(
        "invitations/Accept",
        props! { email => invitation.email, action => route!(store, &token)? },
    ))
}

pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(form): Valid<NewMember>,
) -> laravel::Result<Response> {
    let invitation = find(&token).await?;

    let user = match invitations::accept(invitation, &form.name, &form.password).await {
        Err(error) => match error.downcast_ref::<InvitationError>() {
            Some(problem) => return Ok(unavailable(problem).into_response()),
            None => return Err(error),
        },
        Ok(user) => user,
    };

    auth.login(&user).await?;

    Ok(redirect!(two_factor_enrollments::create).into_response())
}

async fn find(token: &str) -> laravel::Result<Invitation> {
    invitations::find_by_token(token)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

fn unavailable(problem: &InvitationError) -> Page {
    inertia::render("invitations/Unavailable", props! { message => problem.to_string() })
}
