use laravel::{Enum, model::model, str::Uuid, time::Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventAction {
    SecretCreated,
    SecretRevealed,
    SecretUpdated,
    SecretDeleted,
    PageCreated,
    PageUpdated,
    PageDeleted,
    PageRestored,
    PageRevisionRestored,
    PageMoved,
    FolderCreated,
    FolderRenamed,
    FolderMoved,
    FolderDeleted,
    TemplateCreated,
    TemplateUpdated,
    TemplateDeleted,
    GrantChanged,
    UserInvited,
    InvitationRevoked,
    RoleChanged,
    UserRemoved,
    UserRestored,
    Login,
}

#[model]
pub struct AuditEvent {
    pub id: Uuid,
    pub actor_id: Option<u64>,
    pub action: AuditEventAction,
    pub subject_type: String,
    pub subject_id: String,
    pub metadata: Value,
    pub ip: Option<std::net::IpAddr>,
    pub created_at: Timestamp,
}
