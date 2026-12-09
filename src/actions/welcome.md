Riki is your team's wiki for secrets: credentials, API keys, and the notes that explain how to use them, kept together and encrypted on a server you control.

This page is a starting point. Edit it or delete it once you know your way around.

## How Riki is organized

- **Folders** group related pages. They can be nested up to five levels deep, so you can mirror how your team thinks about its systems: by environment, by product, or by vendor.
- **Pages** are written in Markdown and live inside a folder. Use them for runbooks, setup notes, and anything else that gives a secret its context.
- **Secrets** are embedded in pages. A secret stays masked until someone chooses to reveal it, and every reveal is recorded in the audit log.

## Who can see what

Access is granted per folder and applies to everything inside it, including subfolders.

| Level | What it allows |
| --- | --- |
| Reader | Read pages and reveal secrets |
| Editor | Everything a reader can do, plus create and edit pages and secrets |
| Manager | Everything an editor can do, plus rename, move, and delete the folder and manage who has access |

Administrators can see every folder and manage users. Everyone else sees only the folders they have been given access to.

## Getting started

1. Create a folder for the first system you want to document.
2. Add a page to it and write down what someone would need to know to use that system.
3. Add the credentials as secrets, so they are encrypted and masked instead of sitting in the page text.
4. Invite your teammates and give them access to the folders they need.

## Before you store anything important

Riki encrypts every secret with your application key, `APP_KEY`.

- **Back up `APP_KEY`.** If you lose it, your secrets can't be recovered.
- **Keep it apart from your database backups.** Anyone who has both can read every secret.
