use laravel::config::app::App;
use laravel::crypt::{Encrypter, KeyError};
use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType, Media};
use laravel::http::middleware::TrimStrings;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::proxies::TrustedProxies;
use crate::http::middleware::{HandleInertiaRequests, security_headers};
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
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<TrustedProxies>().networks;

            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.append(security_headers);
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
        .with_head(|head, _| {
            // A team's private workspace: nothing in it belongs in a search engine.
            head.defaults(
                Head::new()
                    .description("Your team's documentation and secrets, on your own server.")
                    .hidden_from_robots()
                    .theme_color_for(Media::Light, "#f1f1f1")
                    .theme_color_for(Media::Dark, "#1b1b1b")
                    .icon(Icon::new("/favicon.ico").sizes("32x32"))
                    .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
                    .apple_touch_icon(Icon::new("/apple-touch-icon.png"))
                    .manifest("/site.webmanifest"),
            );
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(12));
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["code", "recovery_code", "value"]);
        })
        .booted(|app| async move {
            // A bad key fails every request while the health check passes, so refuse to serve
            // with one. Other commands skip this, as `key:generate` is how it gets fixed.
            if serving() {
                check_key(app.config().section::<App>())?;
            }
            Ok::<_, laravel::Error>(())
        })
}

fn check_key(app: &App) -> std::io::Result<()> {
    let problem = match Encrypter::from_config(app) {
        Ok(_) => return Ok(()),
        Err(error @ KeyError::InvalidPreviousKey { .. }) => return Err(std::io::Error::other(error)),
        Err(KeyError::Missing) => "APP_KEY isn't set",
        Err(_) => "APP_KEY isn't a valid key",
    };

    Err(std::io::Error::other(format!(
        "{problem}. Generate one with `riki key:generate --show`, and set APP_KEY to the whole line it prints, including `base64:`."
    )))
}

fn serving() -> bool {
    std::env::args()
        .skip(1)
        .find(|argument| !argument.starts_with('-'))
        .is_none_or(|command| command == "serve")
}

pub fn create() -> Application {
    configure().create()
}
