use laravel::{Enum, model::model, str::Uuid, time::Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventAction {
    SecretRevealed,
    SecretUpdated,
    GrantChanged,
    UserInvited,
    Login,
}

#[model]
pub struct AuditEvent {
    pub id: Uuid,
    pub actor_id: Option<u64>,
    pub action: AuditEventAction,
    pub subject_type: String,
    pub subject_id: String,
    pub metadata: serde_json::Value,
    pub ip: Option<std::net::IpAddr>,
    pub created_at: Timestamp,
}
