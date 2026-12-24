<h1>
    <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/riki-logo-paper.svg">
        <img src="docs/images/riki-logo-ink.svg" alt="Riki" height="56">
    </picture>
</h1>

Riki is a self-hosted, open-source wiki for your team's secrets. Organize credentials, API keys, and runbooks into nested folders of Markdown pages, keep every secret encrypted at rest, and control who can see what with role-based access.

Your team runs it on its own infrastructure, so your secrets never leave servers you control.

> [!WARNING]
> Riki is in early development and isn't ready to store production secrets yet. Authentication, invitations, folders with access grants, the page editor, secrets, templates, and the audit log are in place. See [the roadmap](#roadmap).

## Features

- **Secrets encrypted at rest.** Secret values are encrypted with AES-256 before they reach the database, and they never appear in page HTML: the browser fetches a value only when someone clicks to reveal it.
- **Mandatory two-factor authentication.** Every account must set up an authenticator app (TOTP) before it can see anything. Codes can't be reused, and single-use recovery codes cover a lost phone.
- **Role-based access.** Administrators manage users and invitations. Everyone else gets `reader`, `editor`, or `manager` access to folders, and access carries down to everything inside them.
- **Nested folders and Markdown pages.** Organize secrets the way your team thinks about its systems, with secrets embedded right in the documentation that explains them. Type `/` in a page to add a secret, a checklist, a table, or a template.
- **Built for self-hosting.** A single binary plus PostgreSQL, with no external services required. A Docker Compose setup with automatic HTTPS gets it running in minutes.

## Security model

Riki encrypts secrets on the server using the application key (`APP_KEY`). This protects your secrets if someone obtains a copy of your database or its backups.

It doesn't protect against someone who controls both your server and its `APP_KEY`. Riki is not end-to-end encrypted.

> [!IMPORTANT]
> **Back up your `APP_KEY`, and store it separately from your database backups.** If you lose the key, every secret becomes permanently unreadable. If someone gets both the key and a database backup, they can read every secret.

Other protections:

- Passwords are hashed with bcrypt and must be at least 12 characters.
- Logins and two-factor attempts are rate-limited.
- Sessions are encrypted and expire after 30 minutes of inactivity.
- Browser history is encrypted, so the back button can't show pages after you log out.
- New accounts join by invitation only. The first administrator is created through a one-time setup page that disappears once any user exists.

## Self-hosting

Run Riki on your own server with Docker Compose:

```shell
git clone https://github.com/invocation97/riki.git
cd riki/deploy
cp .env.example .env    # then set APP_KEY, APP_URL, RIKI_DOMAIN and DB_PASSWORD
docker compose --profile https up -d
```

[`docs/self-hosting.md`](docs/self-hosting.md) walks through each step, plus backups, upgrades, using your own reverse proxy, and running without Docker.

Each release is published as a Docker image for amd64 and arm64 at [`ghcr.io/invocation97/riki`](https://github.com/invocation97/riki/pkgs/container/riki).

## Development

Riki is built with [Laravel for Rust](https://laravel.com/rust/docs) and an Inertia, React, and TypeScript frontend.

### Requirements

- [Rust](https://rustup.rs) 1.99 or later
- [Node.js](https://nodejs.org) 22.18 or later
- [Docker](https://www.docker.com), for the local PostgreSQL database
- The Laravel CLI (optional but recommended):

    ```shell
    curl -fsSL https://laravel.com/install.sh | sh
    ```

    Without it, replace `laravel <command>` with `cargo run -- <command>` below.

### Running locally

```shell
git clone https://github.com/invocation97/riki.git
cd riki

cp .env.example .env
laravel key:generate

npm install
docker compose up -d
laravel migrate

laravel dev
```

Open http://127.0.0.1:8000. On first run, Riki takes you to a setup page to create the administrator account, then asks you to set up two-factor authentication.

`laravel dev` starts the application, a queue worker, and Vite together, and rebuilds when you change the code. The PostgreSQL container listens on `127.0.0.1:5435`, so it won't clash with another PostgreSQL on the default port.

### Running the tests

```shell
cargo test                    # Rust tests (needs the database container running)
cargo clippy --all-targets    # Rust lints
npm run types:check           # TypeScript
npm run check                 # Frontend lint and formatting
```

## Project layout

| Path | Contents |
| --- | --- |
| `src/models/` | Models, with their factories and policies |
| `src/http/handlers/` | Request handlers, one module per resource |
| `src/http/middleware/` | Middleware, such as the two-factor requirement |
| `src/actions/` | Reusable domain logic, such as two-factor verification |
| `src/routes/web.rs` | Routes |
| `database/migrations/` | Database migrations |
| `resources/js/pages/` | React pages |
| `tests/` | Feature and model tests |
| `deploy/` | The Docker Compose setup for self-hosting |
| `docs/plan.md` | The original architecture plan |
| `docs/self-hosting.md` | The self-hosting guide |

## Roadmap

- [x] PostgreSQL development environment
- [x] Data model: users, invitations, folders, access grants, pages, encrypted secrets, audit log
- [x] First-run setup, login, and logout
- [x] Mandatory two-factor authentication with recovery codes
- [x] Inviting users
- [x] Folders, with access grants and policies
- [x] Pages, stored as Markdown and written in a rich editor, saved when you choose to
- [x] Secrets added with `/secret`, revealed on click, and recorded in an audit trail
- [x] Variables added with `/variable`, for what isn't sensitive, such as URLs and usernames
- [x] Templates written in the page editor, starting with a set the team can change, and saving any page as a template
- [x] Renaming and deleting folders and pages
- [x] Admin screens for users, access, and the audit log
- [x] Moving folders and pages
- [x] Page history with every save, earlier secret values, and a 30-day trash for deleted pages
- [ ] Passkeys (WebAuthn)
- [x] Production Docker image and self-hosting guide
- [ ] Key rotation command

See [`docs/plan.md`](docs/plan.md) for the original design.

## Contributing

Bug reports and pull requests are welcome. [`CONTRIBUTING.md`](CONTRIBUTING.md) explains how to propose a change.

Found a vulnerability? Please report it privately, as [`SECURITY.md`](SECURITY.md) describes, rather than in a public issue.

## License

Riki is open-source software licensed under the [MIT license](LICENSE.md).
