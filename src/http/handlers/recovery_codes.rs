use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

/// Shows freshly generated recovery codes once. Only their hashes are stored, so a refresh can't show them again.
pub async fn show(session: Session) -> laravel::Result<Page> {
    let codes: Vec<String> = session.get("recovery_codes").or_abort(404)?;

    Ok(inertia::render("auth/RecoveryCodes", props! { codes }))
}
