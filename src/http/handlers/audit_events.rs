use std::collections::{HashMap, HashSet};

use laravel::db::col;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Dates, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{AuditEvent, AuditEventAction, Folder, Page as WikiPage, TeamPolicy, Template, User};

/// How many events a screenful shows; "Load older events" brings this many more.
const STEP: u64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Reveals,
    Secrets,
    Pages,
    Access,
    Logins,
}

impl EventKind {
    fn actions(self) -> Vec<AuditEventAction> {
        use AuditEventAction::*;

        match self {
            Self::Reveals => vec![SecretRevealed],
            Self::Secrets => vec![SecretCreated, SecretUpdated, SecretDeleted],
            Self::Pages => vec![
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
            ],
            Self::Access => vec![
                GrantChanged,
                UserInvited,
                InvitationRevoked,
                RoleChanged,
                UserRemoved,
                UserRestored,
            ],
            Self::Logins => vec![Login],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    Day,
    Week,
    Month,
    Quarter,
    All,
}

#[laravel::query]
pub struct Filters {
    kind: Option<EventKind>,
    #[default]
    q: String,
    actor: Option<u64>,
    period: Option<Period>,
}

impl Filters {
    fn period(&self) -> Period {
        self.period.unwrap_or(Period::Week)
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    user.authorize(TeamPolicy::manage, ()).await?;

    let total = matching(&filters).count().await?;
    let users = User::query().order_by(User::name).get().await?;
    let people: Vec<Value> = users
        .iter()
        .map(|person| json!({ "id": person.id, "name": person.name }))
        .collect();
    let shown_filters = json!({
        "kind": filters.kind,
        "q": filters.q,
        "actor": filters.actor,
        "period": filters.period(),
    });

    head::merge(Head::new().title("Audit log"));

    Ok(inertia::render(
        "audit_events/Index",
        props! {
            // Each "Load older events" picks up after the last event shown, so nothing is read twice.
            events => inertia::scroll_with(async move || {
                let events = matching(&filters).cursor_paginate(STEP).await?;
                let described = Described::load(events.items(), &users).await?;

                Ok::<_, laravel::Error>(events.map(|event| described.row(&event)))
            }),
            total,
            filters => shown_filters,
            people,
        },
    ))
}

/// The events the filters select, newest first.
pub(crate) fn matching(filters: &Filters) -> laravel::db::Builder<AuditEvent> {
    let q = filters.q.trim();
    let since = match filters.period() {
        Period::Day => Some(1),
        Period::Week => Some(7),
        Period::Month => Some(30),
        Period::Quarter => Some(90),
        Period::All => None,
    }
    .map(|days: i64| laravel::now().minus(days.days()).timestamp());

    AuditEvent::query()
        .when_some(filters.kind, |query, kind| {
            query.filter(AuditEvent::action.is_in(kind.actions()))
        })
        .when_some(filters.actor, |query, actor| {
            query.filter(AuditEvent::actor_id.eq(actor))
        })
        .when_some(since, |query, since| query.filter(AuditEvent::created_at.ge(since)))
        // The label, title, folder, email and name the event recorded, kept in one indexed column.
        .when(!q.is_empty(), |query| query.filter(col("search_text").contains(q)))
        .latest(AuditEvent::created_at)
        .order_by(AuditEvent::id.desc())
}

/// What an event did and to what, in words, with a link to it when it still exists.
pub(crate) struct Described {
    users: HashMap<u64, String>,
    pages: HashMap<Uuid, String>,
    folders: HashMap<Uuid, String>,
    templates: Vec<Uuid>,
}

impl Described {
    pub(crate) async fn load(events: &[AuditEvent], users: &[User]) -> laravel::Result<Self> {
        // Each id once: many events point at the same page, and every id is one bound parameter.
        let page_ids: Vec<Uuid> = events
            .iter()
            .filter_map(|event| match event.subject_type.as_str() {
                "page" => event.subject_id.parse().ok(),
                _ => event.metadata.get("page_id")?.as_str()?.parse().ok(),
            })
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let ids_of = |subject_type: &str| -> Vec<Uuid> {
            events
                .iter()
                .filter(|event| event.subject_type == subject_type)
                .filter_map(|event| event.subject_id.parse().ok())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect()
        };
        let folder_ids = ids_of("folder");

        Ok(Self {
            users: users.iter().map(|user| (user.id, user.name.clone())).collect(),
            pages: WikiPage::query()
                .filter(WikiPage::id.is_in(&page_ids))
                .filter(WikiPage::deleted_at.is_null())
                .get()
                .await?
                .into_iter()
                .map(|page| (page.id, page.title))
                .collect(),
            folders: Folder::query()
                .filter(Folder::id.is_in(&folder_ids))
                .get()
                .await?
                .into_iter()
                .map(|folder| (folder.id, folder.name))
                .collect(),
            templates: Template::query()
                .filter(Template::id.is_in(ids_of("template")))
                .get()
                .await?
                .into_iter()
                .map(|template| template.id)
                .collect(),
        })
    }

    pub(crate) fn row(&self, event: &AuditEvent) -> Value {
        let (what, subject, href, detail) = self.describe(event);

        json!({
            "id": event.id,
            "action": event.action,
            "what": what,
            "actor": event.actor_id.and_then(|id| self.users.get(&id)),
            "subject": subject,
            "href": href,
            "detail": detail,
            "ip": event.ip,
            "created_at": event.created_at,
        })
    }

    pub(crate) fn describe(&self, event: &AuditEvent) -> (String, String, Option<String>, String) {
        use AuditEventAction::*;

        let text = |key: &str| {
            event
                .metadata
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let number = |key: &str| event.metadata.get(key).and_then(Value::as_i64);
        let page_id: Option<Uuid> = match event.subject_type.as_str() {
            "page" => event.subject_id.parse().ok(),
            _ => event
                .metadata
                .get("page_id")
                .and_then(Value::as_str)
                .and_then(|id| id.parse().ok()),
        };
        let page_title = page_id.and_then(|id| self.pages.get(&id).cloned());
        let page_href = page_id
            .filter(|id| self.pages.contains_key(id))
            .map(|id| format!("/pages/{id}"));
        let on_page = page_title.clone().unwrap_or_else(|| "A deleted page".to_owned());
        let subject_id: Option<Uuid> = event.subject_id.parse().ok();
        let folder_href = subject_id
            .filter(|id| event.subject_type == "folder" && self.folders.contains_key(id))
            .map(|id| format!("/folders/{id}"));
        let template_href = subject_id
            .filter(|id| event.subject_type == "template" && self.templates.contains(id))
            .map(|id| format!("/templates/{id}"));
        let place = |key: &str| match text(key).as_str() {
            "" => "the top level".to_owned(),
            name => name.to_owned(),
        };
        let from_to = format!("From {} to {}", place("from"), place("to"));

        match event.action {
            SecretRevealed => {
                let earlier = event.metadata.get("version").is_some();
                let what = if earlier {
                    "Revealed earlier value"
                } else {
                    "Revealed secret"
                };
                let which = if earlier { "earlier value" } else { "current value" };

                (what.into(), text("label"), page_href, format!("{on_page} · {which}"))
            }
            SecretCreated => ("Created secret".into(), text("label"), page_href, on_page),
            SecretUpdated => {
                let what = if event.metadata.get("restored_version").is_some() {
                    "Put back an earlier value"
                } else if event.metadata.get("value_changed").and_then(Value::as_bool) == Some(true) {
                    "Changed secret value"
                } else if let Some(kind) = event.metadata.get("kind").and_then(Value::as_str) {
                    if kind == "variable" {
                        "Made it a variable"
                    } else {
                        "Made it a secret"
                    }
                } else {
                    "Edited secret"
                };

                (what.into(), text("label"), page_href, on_page)
            }
            SecretDeleted => ("Deleted secret".into(), text("label"), page_href, on_page),
            PageCreated => ("Created page".into(), text("title"), page_href, String::new()),
            PageUpdated => {
                let version = number("revision").map(|n| format!("Version {n}")).unwrap_or_default();

                match event.metadata.get("renamed_from").and_then(Value::as_str) {
                    Some(old) => (
                        "Renamed page".into(),
                        text("title"),
                        page_href,
                        format!("Was {old} · {version}"),
                    ),
                    None => ("Updated page".into(), text("title"), page_href, version),
                }
            }
            PageDeleted => ("Moved page to trash".into(), text("title"), page_href, String::new()),
            PageRestored => (
                "Restored page from trash".into(),
                text("title"),
                page_href,
                String::new(),
            ),
            PageRevisionRestored => {
                let detail = number("restored_revision")
                    .map(|n| format!("Version {n} brought back"))
                    .unwrap_or_default();

                ("Restored version".into(), text("title"), page_href, detail)
            }
            PageMoved => ("Moved page".into(), text("title"), page_href, from_to),
            FolderCreated => (
                "Created folder".into(),
                text("folder"),
                folder_href,
                match text("parent").as_str() {
                    "" => "At the top level".to_owned(),
                    parent => format!("In {parent}"),
                },
            ),
            FolderRenamed => (
                "Renamed folder".into(),
                text("folder"),
                folder_href,
                format!("Was {}", text("renamed_from")),
            ),
            FolderMoved => ("Moved folder".into(), text("folder"), folder_href, from_to),
            FolderDeleted => (
                "Deleted folder".into(),
                text("folder"),
                None,
                match number("erased_pages") {
                    Some(1) => "Erased 1 page from the trash".into(),
                    Some(erased) if erased > 1 => format!("Erased {erased} pages from the trash"),
                    _ => String::new(),
                },
            ),
            TemplateCreated => ("Created template".into(), text("name"), template_href, String::new()),
            TemplateUpdated => ("Updated template".into(), text("name"), template_href, String::new()),
            TemplateDeleted => ("Deleted template".into(), text("name"), None, String::new()),
            GrantChanged => {
                let href = folder_href;
                let person = event
                    .metadata
                    .get("user_id")
                    .and_then(Value::as_u64)
                    .and_then(|id| self.users.get(&id).cloned())
                    .unwrap_or_else(|| "Someone".to_owned());
                let level = match text("level").as_str() {
                    "" => "access removed".to_owned(),
                    level => capitalized(level),
                };

                (
                    "Changed access".into(),
                    text("folder"),
                    href,
                    format!("{person}: {level}"),
                )
            }
            UserInvited => (
                "Sent invitation".into(),
                text("email"),
                None,
                capitalized(&text("role")),
            ),
            InvitationRevoked => (
                "Revoked invitation".into(),
                text("email"),
                None,
                capitalized(&text("role")),
            ),
            RoleChanged => (
                "Changed role".into(),
                text("name"),
                None,
                format!("Now {}", text("role")),
            ),
            UserRemoved => ("Removed access".into(), text("name"), None, text("email")),
            UserRestored => ("Restored access".into(), text("name"), None, text("email")),
            Login => (
                "Logged in".into(),
                String::new(),
                None,
                event.ip.map(|ip| format!("From {ip}")).unwrap_or_default(),
            ),
        }
    }
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();

    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}
