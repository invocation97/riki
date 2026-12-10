use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

/// Defence in depth for an app that holds credentials and renders user-written text: scripts run only
/// with this response's nonce, nothing is fetched from or posted to other sites, and HTTPS sticks.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let nonce = laravel::str::random(32);
    let secure = request.is_secure();

    view::use_csp_nonce(&nonce);

    let response = next.run(request).await;
    let dev_server = vite_dev_server().unwrap_or_default();
    let policy = [
        "default-src 'self'".to_owned(),
        format!("script-src 'nonce-{nonce}' 'strict-dynamic'"),
        // Components set inline styles; a style can't run code, so this is the one inline allowance.
        format!("style-src 'self' 'unsafe-inline' {dev_server}"),
        // Pages may show images from anywhere their authors link to.
        "img-src 'self' data: blob: https:".to_owned(),
        format!("font-src 'self' data: {dev_server}"),
        format!("connect-src 'self' {}", websocket(&dev_server)),
        "object-src 'none'".to_owned(),
        "base-uri 'self'".to_owned(),
        "form-action 'self'".to_owned(),
        "frame-ancestors 'self'".to_owned(),
    ]
    .join("; ");

    let response = response
        .with_header("content-security-policy", policy)
        .with_header("referrer-policy", "same-origin");

    if secure {
        response.with_header("strict-transport-security", "max-age=31536000; includeSubDomains")
    } else {
        response
    }
}

/// While `npm run dev` runs locally, Vite serves the assets and hot updates from its own origin.
fn vite_dev_server() -> Option<String> {
    let app = &laravel::config().app;

    if !app.env.is_local() {
        return None;
    }

    std::fs::read_to_string(app.public_path("hot"))
        .ok()
        .map(|url| url.trim().to_owned())
}

fn websocket(origin: &str) -> String {
    if origin.is_empty() {
        return String::new();
    }

    format!("{origin} {}", origin.replacen("http", "ws", 1))
}
