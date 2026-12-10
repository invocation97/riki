use std::net::IpAddr;

use laravel::model::create;
use serde_json::Value;

use crate::models::{AuditEvent, AuditEventAction, User};

pub async fn record(
    actor: &User,
    action: AuditEventAction,
    (subject_type, subject_id): (&str, String),
    metadata: Value,
    ip: Option<IpAddr>,
) -> laravel::Result<AuditEvent> {
    create!(AuditEvent {
        actor_id: actor.id,
        action,
        subject_type,
        subject_id,
        metadata,
        ip,
    })
    .await
}
