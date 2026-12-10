use laravel::model::{create, update};

use crate::actions::pages::PageError;
use crate::actions::secrets;
use crate::models::{Page, Secret, Template, User};

pub struct Starter {
    pub name: &'static str,
    pub description: &'static str,
    pub body: &'static str,
}

/// Templates every Riki install starts with. A migration adds them once; from then on they are the team's to change.
pub const STARTERS: &[Starter] = &[
    Starter {
        name: "Service credentials",
        description: "Logins and keys for one service, with who owns them and how to rotate them.",
        body: include_str!("../../resources/templates/service-credentials.md"),
    },
    Starter {
        name: "Server access",
        description: "How to reach a server or cluster, and the keys to get in.",
        body: include_str!("../../resources/templates/server-access.md"),
    },
    Starter {
        name: "Runbook",
        description: "Step-by-step instructions for a routine or emergency task.",
        body: include_str!("../../resources/templates/runbook.md"),
    },
    Starter {
        name: "Incident report",
        description: "What happened, why, and what changes so it doesn't happen again.",
        body: include_str!("../../resources/templates/incident-report.md"),
    },
    Starter {
        name: "Onboarding checklist",
        description: "Accounts, access and first tasks for someone joining the team.",
        body: include_str!("../../resources/templates/onboarding.md"),
    },
];

/// The page's text with every secret and variable turned back into an empty placeholder.
pub fn without_secret_values(body: &str, secrets: &[Secret]) -> String {
    let mut text: String = body
        .lines()
        .map(|line| {
            secrets
                .iter()
                .find(|secret| line.trim() == secrets::reference(secret))
                .map_or_else(
                    || line.to_owned(),
                    |secret| secrets::placeholder(secret.kind, &secret.label),
                )
        })
        .collect::<Vec<_>>()
        .join("\n");

    if body.ends_with('\n') {
        text.push('\n');
    }

    text
}

/// Whether the text points at a stored secret. Templates are copied onto new pages, so they hold placeholders only.
pub fn holds_secret(body: &str) -> bool {
    !secrets::references(body).is_empty()
}

pub async fn create(name: &str, description: Option<&str>, body: &str, author: &User) -> laravel::Result<Template> {
    create!(Template {
        name,
        description,
        body,
        created_by_id: author.id,
    })
    .await
}

pub async fn save_from(page: &Page, name: &str, description: Option<&str>, author: &User) -> laravel::Result<Template> {
    let secrets = Secret::query().filter(Secret::page_id.eq(page.id)).get().await?;

    create(name, description, &without_secret_values(&page.body, &secrets), author).await
}

/// Saves the editor's copy, unless the template changed since that copy was loaded at `revision`.
pub async fn save(
    template: &mut Template,
    revision: i32,
    name: &str,
    description: Option<&str>,
    body: &str,
) -> laravel::Result<()> {
    let unchanged_since_loaded = Template::query()
        .filter(Template::id.eq(template.id))
        .filter(Template::revision.eq(revision));

    let saved = update!(unchanged_since_loaded {
        name,
        description,
        body,
        revision: revision + 1,
    })
    .await?;

    if saved == 0 {
        return Err(PageError::Conflict.into());
    }

    *template = Template::find_or_fail(template.id).await?;

    Ok(())
}
