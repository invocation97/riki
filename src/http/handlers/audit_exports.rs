use laravel::http::Download;
use laravel::prelude::*;

use crate::http::handlers::audit_events::{Described, Filters, matching};
use crate::models::{TeamPolicy, User};

/// Every event the audit log's filters select, as a spreadsheet.
pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Download> {
    user.authorize(TeamPolicy::manage, ()).await?;

    let events = matching(&filters).get().await?;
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

/// A CSV cell. A leading =, +, - or @ is defused, so a spreadsheet never runs a cell as a formula.
fn quoted(cell: &str) -> String {
    let safe = if cell.starts_with(['=', '+', '-', '@']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    };

    format!("\"{}\"", safe.replace('"', "\"\""))
}
