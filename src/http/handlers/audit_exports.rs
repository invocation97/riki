use laravel::http::Download;
use laravel::prelude::*;

use crate::http::handlers::audit_events::{Described, Filters, matching};
use crate::models::{TeamPolicy, User};

/// The most events one export holds, so it's built in memory without running the server dry.
pub const MOST: u64 = 50_000;

/// The newest events the audit log's filters select, up to `MOST`, as a spreadsheet.
pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Download> {
    user.authorize(TeamPolicy::manage, ()).await?;

    let events = matching(&filters).limit(MOST).get().await?;
    let users = User::query().get().await?;
    let described = Described::load(&events, &users).await?;
    let mut csv = String::from("When (UTC),Who,Event,On,Detail,IP\n");

    for event in &events {
        let (what, subject, _, detail) = described.describe(event);
        let who = event
            .actor_id
            .and_then(|id| users.iter().find(|user| user.id == id))
            .map(|user| user.name.as_str())
            .unwrap_or("Removed user");
        let ip = event.ip.map(|ip| ip.to_string()).unwrap_or_default();

        let cells = [event.created_at.to_string(), who.to_owned(), what, subject, detail, ip];
        csv.push_str(&cells.iter().map(|cell| quoted(cell)).collect::<Vec<_>>().join(","));
        csv.push('\n');
    }

    Ok(Download::new("riki-audit-log.csv", csv))
}

/// A CSV cell. A leading =, +, -, @, tab or carriage return is defused, so a spreadsheet never runs
/// a cell as a formula.
fn quoted(cell: &str) -> String {
    let safe = if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    };

    format!("\"{}\"", safe.replace('"', "\"\""))
}
