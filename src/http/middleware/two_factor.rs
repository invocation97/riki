use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::two_factor_enrollments;
use crate::models::User;

/// Keeps users who haven't set up two-factor authentication on the enrollment page.
#[middleware]
pub async fn require_two_factor(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.two_factor_confirmed_at.is_none()
    {
        return Ok(redirect!(two_factor_enrollments::create).into_response());
    }

    Ok(next.run(request).await)
}
