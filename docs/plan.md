# Riki: architecture plan

Riki is a self-hostable, open-source wiki for team secrets: nested folders of Markdown pages, with encrypted secrets embedded in those pages and role-based access to them.

> [!NOTE]
> This is the original design, kept for the reasoning behind it. Riki has since moved past it: two-factor authentication, version history, the trash, and search are all built, and the editor uses Lexical. The [README](../README.md) describes what exists today.

This document is the plan for v1. It was written against the bundled `laravel-rust` 0.2.0 docs (find them with `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`). Code blocks are untested sketches of shape, not finished code. Items marked **verify** are assumptions the docs did not confirm.

## Goals

1. Any team can self-host it and owns its data.
2. Role-based access: an admin, plus users with different levels of access.
3. Nested folders (to a fixed maximum depth) containing pages.
4. Secrets are encrypted at rest.
5. Pages are written in a Markdown or Notion-style editor.

## Decisions

These four choices shape the rest of the design. Changing one later is expensive, so settle them before writing migrations.

| # | Decision | Why |
| --- | --- | --- |
| 1 | One team per deployment. No tenant table. | Self-hosted: each team runs its own instance. |
| 2 | Server-side encryption with the framework's `Encrypted<T>`, not end-to-end. | Protects database dumps and backups. End-to-end encryption makes sharing, RBAC and password reset far harder; defer it. |
| 3 | A secret is its own row, referenced from the page body. It is not text inside the body. | Allows masking by default, reveal on demand, an audit entry per reveal, and searchable page text. |
| 4 | Access is granted on folders and inherits downward. Pages and secrets take their folder's access. | Avoids per-page and polymorphic grants in v1. |

What decision 2 does not protect against: anyone holding both the database and `APP_KEY` can read every secret. Say so in the README.

## Data model

Integer ids match the existing `User` (`u64`). `Secret` uses a `Uuid` because its id is written into page bodies and exported Markdown.

### `users` (exists, add a column)

| Column | Type | Notes |
| --- | --- | --- |
| `role` | enum column | `admin` or `member`. Instance-level role only. |

### `invitations`

| Column | Type | Notes |
| --- | --- | --- |
| `email` | string | |
| `role` | enum column | Role the user gets on acceptance. |
| `token_hash` | string, unique | Store a hash; the plain token only ever appears in the emailed link. |
| `invited_by_id` | foreign id → `users` | |
| `expires_at` | timestamp | |
| `accepted_at` | timestamp, nullable | |

There is no open registration. Users arrive by invitation, except the first admin (see "First run").

### `folders`

| Column | Type | Notes |
| --- | --- | --- |
| `parent_id` | foreign id → `folders`, nullable | `restrict_on_delete`: a folder must be empty to be deleted. |
| `name` | string | Unique per parent. |
| `depth` | small integer | Number of ancestors. A root folder is `0`. |
| `path` | string, indexed | Ancestor ids only: `/` for a root, `/1/5/` for a folder under 5 under 1. |
| `position` | integer | Sort order among siblings. |

`path` holds ancestors only so it is known before the row is inserted. It gives two cheap operations:

- **Ancestors of a folder**: parse `path`. No query.
- **Descendants of folder 9 at `/1/5/`**: `path LIKE '/1/5/9/%'`.

Depth limit: one constant (start with 5), checked in the create and move actions and backed by a `table.check(...)` constraint on `depth`.

### `folder_grants`

| Column | Type | Notes |
| --- | --- | --- |
| `folder_id` | foreign id → `folders` | `cascade_on_delete`. |
| `user_id` | foreign id → `users` | `cascade_on_delete`. |
| `level` | enum column | `reader`, `editor` or `manager`. |

Unique on `(folder_id, user_id)`.

### `pages`

| Column | Type | Notes |
| --- | --- | --- |
| `folder_id` | foreign id → `folders` | Every page lives in a folder. |
| `title` | string | |
| `body` | text | Markdown, stored in plaintext. |
| `position` | integer | |
| `created_by_id`, `updated_by_id` | foreign id → `users` | `null_on_delete`. |

### `secrets`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | uuid | Generated as a v7 UUID on create. |
| `page_id` | foreign id → `pages` | `cascade_on_delete`. |
| `label` | string | Shown while the value is masked. |
| `value` | text | Ciphertext. Must be `text`: ciphertext length varies. |
| `created_by_id` | foreign id → `users` | `null_on_delete`. |

The page body refers to a secret as `{{secret:<uuid>}}`. Saving a page never deletes secrets that are no longer referenced; show them as "unlinked" on the page instead, so a careless edit cannot destroy a credential.

### `audit_events`

| Column | Type | Notes |
| --- | --- | --- |
| `actor_id` | foreign id → `users`, nullable | `null_on_delete`. |
| `action` | enum column | `secret_revealed`, `secret_updated`, `grant_changed`, `user_invited`, `login`, and so on. |
| `subject_type`, `subject_id` | string | What the action touched. |
| `metadata` | jsonb | Never a secret value. |
| `ip` | ip address | |
| `created_at` | timestamp | Append-only: no `updated_at`, no update or delete paths. |

### Model sketches

```rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role { Admin, Member }

// Declaration order makes `level >= AccessLevel::Editor` work.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccessLevel { Reader, Editor, Manager }

#[model]
pub struct Folder {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub depth: i16,
    pub path: String,
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub parent: BelongsTo<Option<Folder>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Folder>,
    #[has_many]
    pub pages: HasMany<Page>,
    #[has_many]
    pub grants: HasMany<FolderGrant>,
}

#[model]
pub struct Secret {
    pub id: Uuid,
    pub page_id: u64,
    pub label: String,
    #[serde(skip)]
    pub value: Encrypted<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Notes:

- `Encrypted<T>` does not implement `Serialize`, and `#[model]` rejects it without `#[serde(skip)]`. The compiler stops a secret from reaching the frontend by accident.
- Encrypted columns cannot be filtered by value. Only `is_null()` works on them.
- **Verify**: the docs do not show a model with a `#[belongs_to]` pointing at itself. Test `Folder::parent` and `Folder::children` before building on them.
- Each model's policy and factory go in the same file as the model, re-exported from `src/models/mod.rs`.

### Moving a folder

The framework has no tree helper, so the move action does this inside `db::transaction`:

1. Reject the move if the target is the folder itself or has the folder's id in its `path` (a cycle).
2. Compute the depth change and reject if the deepest descendant would pass the limit.
3. Update the folder's `parent_id`, `path` and `depth`.
4. Rewrite the `path` prefix and shift `depth` for every descendant in one bulk update.

Bulk query updates skip model hooks and events, so nothing may depend on them firing for step 4.

## Access control

Two layers:

- **Instance role** (`User.role`): admins manage users, invitations and all folders.
- **Folder grant** (`FolderGrant.level`): what a member may do inside a folder and everything below it.

| Level | May |
| --- | --- |
| `reader` | Read pages, reveal secrets. |
| `editor` | Reader, plus create and edit pages and secrets. |
| `manager` | Editor, plus rename, move and delete the folder and manage its grants. |

**Effective access** is the highest grant the user holds on the folder or any ancestor. Grants only add; there are no deny rules. Implement this once, for example `Folder::access_for(&user) -> laravel::Result<Option<AccessLevel>>`, as a single query over `folder_grants` using the ids from `path` plus the folder's own id. Every policy calls it.

```rust
pub struct FolderPolicy;

#[policy]
impl FolderPolicy {
    fn before(user: &User) -> Option<bool> {
        (user.role == Role::Admin).then_some(true)
    }

    pub async fn view(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(_) => Access::allow(),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn update(user: &User, folder: &Folder) -> laravel::Result<Access> {
        // Manager → allow; a lower level → deny; no access → deny_as_not_found.
    }
}
```

- Use `Access::deny_as_not_found()` when the user has no access at all, so the response does not confirm the folder exists.
- `PagePolicy` and `SecretPolicy` load the folder and delegate to the same function.
- A policy checks one record. The sidebar needs "every folder this user can see", which is a separate query scope on `Folder`.
- Hiding a button does not protect an endpoint. Every handler authorizes.

Open question: when a member has a grant on `/A/B` only, does the sidebar show `A` as an unclickable parent, or show `B` as a root? Showing `B` as a root is simpler and leaks nothing.

## Errors

The framework already handles most failures. Use the right mechanism for each kind:

| Situation | Mechanism |
| --- | --- |
| Record does not exist | Route model binding and `find_or_fail` already return 404. |
| User lacks access | Policies. No error type. |
| User can fix it in the form (name taken, too deep) | `invalid!(field => "...")`: redirects back with field errors. |
| A domain rule is broken | A `thiserror` enum deriving `Status`, kept in `src/support/`. |
| Unexpected failure | Return it with `?`. It becomes a logged 500, with the message hidden outside debug mode. |

```rust
use laravel::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum TreeError {
    #[error("Folders can be nested at most {max} levels deep")]
    #[status(422)]
    TooDeep { max: u8 },

    #[error("A folder can't be moved into itself or one of its descendants")]
    #[status(422)]
    Cycle,

    #[error("This folder still contains pages or folders")]
    #[status(409)]
    NotEmpty,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum InvitationError {
    #[error("This invitation has expired")]
    #[status(410)]
    Expired,

    #[error("This invitation has already been used")]
    #[status(409)]
    AlreadyAccepted,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum UserError {
    #[error("The last administrator can't be removed or demoted")]
    #[status(409)]
    LastAdmin,
}
```

Actions return these typed errors. Where the error comes from a form field, the handler turns it into `invalid!` so the user sees it beside the field instead of on an error page. Tests assert on the type with `assert_error::<TreeError>()`.

## Handlers and routes

Handlers stay resource-shaped. An operation that is not CRUD becomes its own resource.

| Handler module | Actions | Purpose |
| --- | --- | --- |
| `setup` | `create`, `store` | First-run admin creation. |
| `sessions` | `create`, `store`, `destroy` | Login and logout. |
| `invitations` | `index`, `store`, `destroy` | Admin: invite and revoke. |
| `invitation_acceptances` | `create`, `store` | Invitee sets a name and password. |
| `folders` | CRUD | |
| `folder_moves` | `store` | Move a folder. |
| `folder_grants` | `index`, `store`, `update`, `destroy` | Nested under a folder. |
| `pages` | CRUD | |
| `page_moves` | `store` | Move a page to another folder. |
| `secrets` | `store`, `update`, `destroy` | Nested under a page. No `show`. |
| `secret_reveals` | `store` | Returns the plaintext as JSON and writes an audit event. |
| `users` | `index`, `update`, `destroy` | Admin only. |
| `audit_events` | `index` | Admin only. |

Multi-step operations go in `src/actions/` (`actions::folders::move_to`, `actions::invitations::accept`, `actions::audit::record`).

### First run

`setup` works only while the `users` table is empty, and creates the first admin. After that it returns 404. A console command that does the same is a useful alternative for scripted installs.

## Handling secrets safely

- **Never put a secret value in Inertia props.** Props are embedded in the page HTML. The page load sends labels and ids only; the value comes from `secret_reveals::store` when the user clicks reveal.
- **Mark reveal responses `cache-control: no-store`.**
- **Keep secrets out of old input.** A failed validation flashes submitted fields into the session. Call `errors.dont_flash(["value"])` in `with_errors` in `src/app.rs`.
- **Audit entries must survive a rollback.** Write them on `db::default_connection()?.outside_transaction()`.
- **Rate-limit** login, invitation acceptance and secret reveal.
- **Sessions**: shorten `SESSION_LIFETIME` and consider `SESSION_ENCRYPT=true`.

### Keys

- Losing `APP_KEY` loses every secret. Operator docs must say: back up the key, and store it apart from database backups.
- Rotation: move the current key into `APP_PREVIOUS_KEYS`, generate a new one, then re-encrypt. Ship a `secrets:reencrypt` console command that rewrites every row where `value.uses_previous_key()` is true (the encryption guide has this exact pattern).
- `APP_KEY` also signs cookies, and the docs show no way to give `Encrypted<T>` a separate key. A dedicated data key would mean writing the crypto yourself. Accept the shared key for v1.
- The default cipher is `AES-256-CBC` with a MAC. `APP_CIPHER` can select `AES-256-GCM`. Changing the cipher makes existing ciphertext unreadable, so choose before any real data exists.

## Editor

Store Markdown as the source of truth. It is portable and exportable, which serves the "team owns its data" goal.

Recommended: Tiptap, with a custom inline node for a secret reference that serializes to `{{secret:<uuid>}}` and renders as a masked chip with a reveal button. **Verify** its current Markdown support before committing to it; a plain CodeMirror Markdown editor with preview is the fallback.

Creating a secret from the editor is two steps: `secrets::store` returns the new id, then the editor inserts the reference.

## Self-hosting

- A release build is one binary with migrations built in. It needs `public/`, `resources/views/` and `storage/` beside it.
- Ship a production `Dockerfile` and a compose file with the app and Postgres. The current `docker-compose.yml` is for development only.
- Container settings: `APP_ENV=production`, `APP_DEBUG=false`, `SERVER_HOST=0.0.0.0`, and `trust_proxies` for whatever terminates HTTPS.
- Run `migrate --force` on each deploy, plus one `queue:work` process if anything is queued (invitation emails).
- Sessions, cache and queue already default to the database, so Redis is not required. Consider dropping the unused `redis` and `sqs` Cargo features to cut build time and dependencies.
- PostgreSQL only for v1.

## Build order

Each step ends with feature tests under `tests/`.

1. **Auth**: `role` on users, login and logout, first-run setup, invitations.
   Docs: `authentication.md`, `hashing.md`, `rate-limiting.md`, `mail.md`.
2. **Folders**: migration, model, create/rename/delete, the depth limit, moving.
   Docs: `models.md`, `model-relationships.md`, `schema.md`, `database.md` (transactions).
3. **Grants and policies**: `folder_grants`, `access_for`, the three policies, the visible-folders scope. Test every level against every action.
   Docs: `authorization.md`.
4. **Pages**: CRUD and the editor.
   Docs: `inertia.md`, `validation.md`.
5. **Secrets**: encrypted model, the reveal endpoint, the editor node, audit events.
   Docs: `encryption.md`, `errors.md`.
6. **Admin screens**: users, grants, the audit log.
7. **Self-hosting**: production image, `secrets:reencrypt`, operator docs.
   Docs: `deployment.md`, `console.md`.

## Not in v1

- End-to-end (zero-knowledge) encryption.
- User groups as grant targets.
- Per-page grants.
- Page and secret version history.
- Trash. The schema builder has a `soft_deletes()` column, but the docs show no model-level soft-delete support, so it would mean filtering on `deleted_at` by hand. v1 deletes for real, after a confirmation.
- Two-factor authentication. The docs show no built-in TOTP.
- API tokens for CLI and CI use (a `RequestGuard` with hashed tokens).
- Search, limited to page titles and bodies. Secrets are never indexed.
