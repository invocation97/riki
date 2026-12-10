use std::collections::HashMap;
use std::net::IpAddr;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit;
use crate::models::{AuditEventAction, Page, Secret, SecretKind, SecretVersion, User};

/// How a page's Markdown points at one of its secrets. The value itself never appears in the page.
pub fn reference(secret: &Secret) -> String {
    format!("{{{{secret {}}}}}", secret.id)
}

/// A slot in a template: it keeps the label and asks for a value when the template is used.
pub fn placeholder(kind: SecretKind, label: &str) -> String {
    let tag = match kind {
        SecretKind::Secret => "secret",
        SecretKind::Variable => "variable",
    };

    format!("{{{{{tag} \"{}\"}}}}", label.replace('"', "'"))
}

/// The secrets a page's text points at, in the order they appear.
pub fn references(body: &str) -> Vec<Uuid> {
    body.lines()
        .filter_map(|line| line.trim().strip_prefix("{{secret ")?.strip_suffix("}}")?.parse().ok())
        .collect()
}

fn subject(secret: &Secret) -> (&'static str, String) {
    ("secret", secret.id.to_string())
}

pub async fn create(
    page: &Page,
    kind: SecretKind,
    label: &str,
    value: &str,
    author: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<Secret> {
    db::transaction(async |_| {
        let secret = create!(Secret {
            page_id: page.id,
            kind,
            label,
            value,
            created_by_id: author.id,
            updated_by_id: author.id,
        })
        .await?;

        record_version(&secret, author).await?;

        audit::record(
            author,
            AuditEventAction::SecretCreated,
            subject(&secret),
            json!({ "label": secret.label, "page_id": page.id }),
            ip,
        )
        .await?;

        Ok(secret)
    })
    .await
}

/// Changes the kind and label, and the value too when one is given. The old value stays in the history.
pub async fn update(
    secret: &mut Secret,
    kind: SecretKind,
    label: &str,
    value: Option<&str>,
    editor: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<()> {
    let kind_changed = secret.kind != kind;

    db::transaction(async |_| {
        match value {
            Some(value) => {
                update!(secret {
                    kind,
                    label,
                    value,
                    updated_by_id: editor.id
                })
                .await?;
                record_version(secret, editor).await?;
            }
            None => {
                update!(secret {
                    kind,
                    label,
                    updated_by_id: editor.id
                })
                .await?;
            }
        };

        audit::record(
            editor,
            AuditEventAction::SecretUpdated,
            subject(secret),
            json!({
                "label": secret.label,
                "page_id": secret.page_id,
                "value_changed": value.is_some(),
                "kind": kind_changed.then_some(kind),
            }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

/// Puts an earlier value back. It becomes the newest version, so the one it replaces stays in the history.
pub async fn restore_version(
    secret: &mut Secret,
    version: &SecretVersion,
    editor: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let value = version.value.clone();

        update!(secret {
            value,
            updated_by_id: editor.id
        })
        .await?;
        record_version(secret, editor).await?;

        audit::record(
            editor,
            AuditEventAction::SecretUpdated,
            subject(secret),
            json!({
                "label": secret.label,
                "page_id": secret.page_id,
                "value_changed": true,
                "restored_version": version.id,
            }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

/// Takes the secret off its page. Its values stay in the page's history until the page itself is deleted.
pub async fn delete(secret: &mut Secret, actor: &User, ip: Option<IpAddr>) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(secret {
            deleted_at: Some(laravel::now().timestamp())
        })
        .await?;

        audit::record(
            actor,
            AuditEventAction::SecretDeleted,
            subject(secret),
            json!({ "label": secret.label, "page_id": secret.page_id }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

/// Every reveal is recorded before the value is handed out.
pub async fn reveal(secret: &Secret, viewer: &User, ip: Option<IpAddr>) -> laravel::Result<String> {
    audit::record(
        viewer,
        AuditEventAction::SecretRevealed,
        subject(secret),
        json!({ "label": secret.label, "page_id": secret.page_id }),
        ip,
    )
    .await?;

    Ok(String::clone(&secret.value))
}

/// An earlier value is revealed like the current one: only after the reveal is on record.
pub async fn reveal_version(
    secret: &Secret,
    version: &SecretVersion,
    viewer: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<String> {
    audit::record(
        viewer,
        AuditEventAction::SecretRevealed,
        subject(secret),
        json!({ "label": secret.label, "page_id": secret.page_id, "version": version.id }),
        ip,
    )
    .await?;

    Ok(String::clone(&version.value))
}

/// The newest version of each secret the page's text shows, by secret. A secret the text left out
/// isn't part of what the page says, even while it waits to be put back.
pub async fn current_versions(page: &Page) -> laravel::Result<HashMap<Uuid, Uuid>> {
    let ids: Vec<Uuid> = Secret::query()
        .filter(Secret::page_id.eq(page.id))
        .filter(Secret::id.is_in(references(&page.body)))
        .get()
        .await?
        .iter()
        .map(|secret| secret.id)
        .collect();

    let versions = SecretVersion::query()
        .filter(SecretVersion::secret_id.is_in(&ids))
        .order_by(SecretVersion::created_at)
        .order_by(SecretVersion::id)
        .get()
        .await?;

    // Ordered oldest first, so each secret ends up with its newest version.
    Ok(versions
        .into_iter()
        .map(|version| (version.secret_id, version.id))
        .collect())
}

async fn record_version(secret: &Secret, author: &User) -> laravel::Result<SecretVersion> {
    create!(SecretVersion {
        secret_id: secret.id,
        kind: secret.kind,
        value: secret.value.clone(),
        created_by_id: author.id,
    })
    .await
}
