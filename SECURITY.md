# Security policy

Riki stores other people's secrets, so security reports come first.

## Reporting a vulnerability

Please don't open a public issue. [Report it privately on GitHub](https://github.com/invocation97/riki/security/advisories/new) instead, and include:

- what an attacker can do, and what access they need first
- the steps to reproduce it
- the version of Riki you're running

Use made-up secrets in your report, never real ones.

We'll reply in the advisory, work on the fix there with you, and credit you when it's published unless you'd rather we didn't.

## Supported versions

Riki is in early development. Only the latest release gets security fixes.

## What Riki protects against

The README's [security model](README.md#security-model) describes what Riki protects and what it doesn't. In particular, someone who holds both the database and `APP_KEY` can read every secret. That's a known limit of the design, not a vulnerability.
