use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TrimStrings;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::proxies::TrustedProxies;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<TrustedProxies>().networks;

            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
            // Whitespace in a secret value or a page body is the user's, not noise.
            middleware.replace(TrimStrings::except([
                "password",
                "password_confirmation",
                "current_password",
                "value",
                "body",
            ]));
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(12));
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["code", "recovery_code", "value"]);
        })
}

pub fn create() -> Application {
    configure().create()
}
