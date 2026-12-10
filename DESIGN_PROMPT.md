# Riki: UX redesign brief

You're redesigning the interface of **Riki**, a self-hosted wiki where a team keeps its secrets (passwords, API keys, credentials) inside the documentation that explains them. The product works. What's wrong is the UX: commands are hidden, scattered or in illogical places.

**Goal:** a clean, calm interface where every command is easy to reach and sits where you'd expect it. When someone needs to do something, they should never have to wonder where it is.

Read the whole brief before designing. The "Constraints" section is binding. The "Current problems" section is what you're fixing.

---

## 1. Product in one paragraph

Riki stores a team's knowledge in **nested folders** of **Markdown pages**. Inside a page, a writer can embed **secrets**, which are masked until someone clicks to reveal them, and **variables** (URLs, usernames, hosts), which are shown in plain text with a copy button. Every reveal of a secret is written to an **audit log**. Every save of a page is kept as a **version**, and every change to a secret's value is kept as an **earlier value**. Deleted pages go to a **trash** for 30 days. **Templates** are reusable starting points for pages. Access is per folder and is inherited by everything inside the folder. The audience is developers and ops people at small or mid-size companies, who use it every day, under time pressure ("what's the prod DB password?"), often from the keyboard.

## 2. Users, roles and permissions

- **Admin** (workspace role): opens everything, manages the team (invitations, roles), reads the audit log, creates top-level folders.
- **Member** (workspace role): sees only the folders shared with them.
- A member's **access to a folder** is one of the following levels, and it applies to everything inside the folder:
  - **Reader**: reads pages, reveals and copies secrets, browses history.
  - **Editor**: everything a reader can do, plus creating, editing, moving and deleting pages and secrets, restoring old versions and earlier values, restoring from the trash, and saving pages as templates.
  - **Manager**: everything an editor can do, plus creating subfolders, renaming, moving and deleting folders, and managing who has access.
- Commands the user can't perform are **hidden**, not shown disabled. The design must still look complete for a reader, who sees few commands.

## 3. Full feature and command inventory

Every item here needs a clear, findable home in the new design.

### Global / navigation
- Workspace name (links home), and a collapsible sidebar.
- **Folder tree** with the pages nested inside it. It shows the first 8 pages of each folder, then a "N more…" link to the folder. Folders on the path to the current screen start expanded.
- Home.
- Templates.
- Trash (for editors and above).
- Team (admins).
- Audit log (admins).
- Account menu: name, email, log out.
- **Create:**
  - New page, which opens a dialog with a title and a folder picker (a tree).
  - New folder, which opens a dialog with a name and a parent picker (admins can choose the top level).
- Toast notifications after actions, such as "Moved X to the trash."

### Folder screen
- Lists its subfolders and its pages.
- Has an empty state.
- Commands: New page, New subfolder, **Access** (opens a dialog to grant or change a person's level, remove access, and view access inherited from parent folders), Rename folder, Move folder (tree picker), Delete folder (only when it's empty or holds only trashed pages; confirmation required).

### Page screen (the core screen)
- The title can be edited inline. There's an "Updated <date> by <name>" line.
- A rich-text editor based on Lexical, with Markdown underneath. It supports headings, lists, checklists, tables, code and links.
- A **slash menu** (`/`) with these commands: Secret, Variable, Template (insert one), Text, Heading 1/2/3, Bulleted list, Numbered list, Checklist, Table, Code block, Quote, Divider.
- **No autosave.** Saving is explicit:
  - **Save** and **Discard** controls appear when there are unsaved changes.
  - Leaving with unsaved changes asks for confirmation.
  - If someone else saved while you were editing, a banner offers "Copy my text" and "Load their version".
- **Secret block** (an inline card):
  - Shows the label, a masked value, **Reveal** (audited, rate-limited) and **Copy**.
  - Its menu has Edit (label, value, the switch between secret and variable, and a password generator), **Earlier values**, and Delete.
- **Variable block**:
  - Shows the label, the plain value, a clickable link when the value is a URL, and Copy.
  - Its menu has the same items as the secret block's menu.
- Page commands:
  - Save as template (name and description; secret values are never copied).
  - Move page (tree picker).
  - **History**.
  - Copy as Markdown (secrets stay as references).
  - Delete page (moves it to the trash; confirmation required).

### Page history (the screen being redesigned the most)
- Every save is a **version**: number, date, author, and the title at that time.
- Viewing a version:
  - The page is rendered read-only as it was.
  - Its secrets reveal **the value they held at that save**. Each reveal is audited.
- A **Changes** view shows a line diff against the previous version: added lines, removed lines, and unchanged runs folded into "⋯ N unchanged lines". Secrets are named as "Secret: Label", not by their ID. A title rename is called out.
- **Restore this version** (editors) saves the old text as a new version. Nothing is lost, and secrets deleted since then come back.
- Gaps to solve:
  - You can only compare a version with the one just before it. There's no way to compare any two versions, or a version with the current one.
  - The list has no paging, filtering or grouping.

### A secret's earlier values
- A dialog lists every value the secret has had, with date and author. "Current" marks the one in use.
- Each value can be revealed (audited), hidden again and copied.
- **Use this value** (editors) makes an old value current again.
- Today this lives in the secret's "…" menu as "Earlier values", which is disconnected from page history.

### Templates
- The **list**:
  - shows each template's name, description and author;
  - has a New template command.
- The **template editor**:
  - works the same as the page editor, but secrets and variables are **placeholders** ("{{secret "Password"}}") that ask for a value when a page is created from the template;
  - has Copy as Markdown and Delete template.
- **Starting a page from a template:** the slash menu has a Template command, and an empty page offers a template picker.

### Trash
- Lists deleted pages, each with:
  - its title and the folder it was in;
  - who deleted it and when;
  - when it will be erased (30 days after deletion).
- Each page has a **Restore** command (editors).
- A daily job erases expired pages, and there's no manual "empty trash". The screen has an empty state.

### Team (admin)
- Lists members and their roles, and pending invitations with a **Revoke** command.
- **Invite someone**: email and a role (Member or Admin). The invitation email holds a one-time link that expires after 7 days.

### Audit log (admin)
- A chronological list of events: page created, updated, moved, deleted, restored; a version restored; secret created, updated (including value changes, kind changes and restored values), deleted; secret revealed (current or earlier value); access granted, changed, removed; invitations; logins.
- Today it has no filtering.

### Auth (outside the app shell)
- One-time setup of the first admin.
- Login, then a TOTP two-factor challenge (mandatory for everyone), TOTP enrollment, and recovery codes.
- Accepting an invitation, plus an "invitation unavailable" screen.

## 4. Current layout and its problems (what to fix)

Current shell:
- Astryx `AppShell` with a `SideNav` on the left (the folder tree, then a Workspace section with Home, Templates, Trash, Team and Audit log, then the account menu at the bottom).
- The content area is 960px wide.
- The header holds breadcrumbs and the screen's primary actions.

Problems:
1. **A radial "pen" button in the bottom-right corner holds most commands.** It opens two rings of icon-only buttons: an inner ring for create commands and an outer ring for the current screen's commands. History, Move, Save as template, Copy as Markdown, Delete, and Rename/Move/Delete folder are all **hidden** there. Users don't find them, the icons are ambiguous, the button covers content, and it has to dodge toasts.
2. **Commands are split across three places** with no clear rule: the header (Access, New page, Save/Discard), the radial menu, and per-block "…" menus.
3. **History is buried** behind the radial menu, and once there it's weak. Comparison only goes one step back. Nothing on the page says "this page has 14 versions, last edited by X". Secret value history is a separate dialog behind the block menu, with no link from page history.
4. **No keyboard path.** There's no command palette, no shortcut for save, search, new page or history, and no global search at all.
5. The **Trash** sits as a top-level nav item next to Home, even though people rarely visit it.
6. A folder's **Access** is a ghost text button. Who can see a folder isn't visible until you open the dialog.
7. The **Home** screen is close to empty, with no recent pages or favourites.

## 5. Design principles and decisions to keep

- **Security is shown honestly.** Secrets are masked by default, and every reveal is audited, which the interface should say quietly ("Reveals are logged"). A revealed value never stays visible forever (it hides again on blur or after a timeout). Variables are visibly different from secrets.
- **Explicit save, no autosave.** Saving is a deliberate act. "Unsaved changes" must always be obvious.
- **Nothing is lost silently.** Restores create new versions, deletes go to the trash, and destructive commands always confirm, saying exactly what will happen.
- **Calm and dense, not decorative.** This is a daily tool: data in rows and lists, not cards; a neutral palette; one accent; little chrome.
- **Hide what you can't do**, as described in the permissions section.
- **Copy rules:** plain, short, sentence case. Buttons say what they do ("Move to trash", not "OK"). No exclamation marks or jargon.
- Light **and** dark mode, both first-class.

## 6. What I want from you

1. **An information architecture and command map.** For every command in section 3, say where it lives and why. Propose one consistent rule. For example: primary command → header button; screen commands → a header "…" overflow menu; object commands → that object's row or block menu; everything → a ⌘K command palette. Remove the radial menu unless you have a strong reason to keep a version of it.
2. **A command palette (⌘K)** that does three things: searches page and folder titles, runs any command available on the current screen, and offers create commands. Include its result groups and keyboard behaviour.
3. **Keyboard shortcuts** for the frequent actions: save (⌘S), search/palette, new page, history, reveal or copy a focused secret. They should be visible in menus and tooltips.
4. **A redesigned history experience:**
   - It must be reachable in one click from the page, for example a "14 versions · edited 2h ago by Ana" affordance near the title, or a side panel.
   - Comparing **any two versions**, including a version against the current one.
   - A long list that stays usable, for example grouped by day.
   - Clear restore actions.
   - A good way to connect a secret's earlier values with the page versions, for example opening a version shows each secret's value at that time, and a secret's history links to the page versions where its value changed.
   - Decide between a **side panel** over the page and a **full screen**, and justify the choice.
5. **Screens to deliver**, each in a default state, plus an empty state where one exists and a reader's view (fewest permissions) where it differs:
   - App shell and sidebar.
   - Home: propose content, such as recent pages, recently revealed, or folders shared with me.
   - Folder.
   - Page, both reading and editing with unsaved changes, plus a secret block and a variable block in every state: masked, revealed, copied, and the menu open.
   - Page history and compare.
   - A secret's earlier values.
   - Templates list and template editor.
   - Trash.
   - Team.
   - Audit log, with filters.
   - The command palette.
   - Dialogs: new page, new folder, move, access, add/edit secret, and the delete confirmation.
6. **A handoff spec.** For each screen, the Astryx components used (see below), the layout structure, and the tokens used. Flag any place where you need something Astryx doesn't have.

## 7. Constraints (binding): design system and build

The prototype must be buildable with the existing stack without custom CSS frameworks.

**Stack**
- The backend is Laravel for Rust, which renders pages server-side through **Inertia v3**. Every screen is a React page that receives props, and navigation happens through Inertia visits, not a client-side router.
- **React 19 + TypeScript**, built with **Vite+** (`vp`).
- **Astryx design system v0.7** (`@astryxdesign/core`, `@astryxdesign/richtext` for the editor) with **StyleX** for styling.
- **Heroicons v2** (24/outline for UI, 24/solid for selected states).
- The editor is **Lexical**, wrapped by Astryx RichText, with Markdown underneath.

**Astryx rules**
- Build only from Astryx components: no raw `<div>`/`<span>`, no `className`, no inline `style`, no hex or px values.
- Lay out with `VStack`/`HStack`/`Layout`, and style with component props first, then `xstyle` with tokens.
- Dense data goes in `List`/`ListItem` or `Table`, not lists wrapped in cards.
- `Badge` is for **counts only**. Use `Text` or a `Token` for labels.
- Text in buttons, badges and tabs goes in a `label` prop. Booleans are named `is…`/`has…`.
- Components available include:
  - Structure: AppShell, SideNav (SideNavHeading, SideNavSection, SideNavItem with nesting and collapse), Layout (LayoutHeader, LayoutContent), Breadcrumbs.
  - Actions and menus: Button (variants primary/secondary/ghost, sizes sm/md/lg, icon-only, tooltip, isLoading), DropdownMenu (sections, destructive items).
  - Dialogs and feedback: Dialog/DialogHeader, AlertDialog, Banner, Toast (useToast), EmptyState, Spinner, Skeleton.
  - Lists and data: List/ListItem (href, isSelected, start/endContent, description, density), Table.
  - Navigation within a screen: SegmentedControl, Tabs.
  - Text and content: Text (types: label, supporting, code), Heading, Link (isExternalLink), Markdown (with plugins), Avatar, Card (muted variant).
  - Form fields: TextField, Select/Combobox with search, Checkbox, Switch.
  - Misc: Tooltip, Icon, NavIcon, Popover, Token.
- If you need a command palette, a split view or a resizable panel, check whether Astryx provides one. If it doesn't, design it from Popover/Dialog + List and say so.

**Theme: "neutral" (Astryx theme-neutral)**
- An OKLCH palette in light and dark. The accent is near-black in light mode (`#1b1b1b`) and near-white in dark mode (`#f1f1f1`), which gives a monochrome, editorial feel.
- Background tokens:
  - `--color-background-body`: `#f1f1f1` light / `#1b1b1b` dark.
  - `--color-background-surface`, `--color-background-card` and `--color-background-popover`: white in light mode, `#262626`/`#1b1b1b` in dark mode.
  - `--color-background-muted`.
- Text tokens: `--color-text-primary`, `--color-text-secondary` (`#474747` light), `--color-text-disabled`.
- Border tokens: `--color-border` (a translucent hairline), `--color-border-emphasized`, `--color-border-control`.
- Status colours, each with a muted background and an "on-muted" text colour:
  - `--color-success` `#198100`;
  - `--color-error` `#c9303a`;
  - `--color-info` `#0074e2`;
  - warning, a yellow.
- Category colours (blue, cyan, green, orange, pink, purple, red, teal, yellow), each with background, border, text and icon variants, for tags or kinds if needed.
- Diff colours: `--color-success-muted` for added lines and `--color-error-muted` for removed ones.
- Type:
  - **Figtree** (400/500/600/700) for body and headings;
  - the system monospace stack (`ui-monospace, "SF Mono", …`) for code and secret values;
  - a scale from `--font-size-4xs` to `--font-size-5xl`.
- Radius:
  - `--radius-inner` 0.375rem;
  - `--radius-element` 0.625rem (controls);
  - `--radius-container` 0.75rem (cards and panels);
  - `--radius-page` 1.75rem;
  - `--radius-full`.
- Spacing comes from `--spacing-*` tokens (a 4px-based scale up to `--spacing-12`). Element heights come from `--size-element-*`.
- Elevation: `--shadow-low`, `--shadow-med`, `--shadow-high`. Selection and hover rings: `--shadow-inset-selected` and `--shadow-inset-hover` (blue).
- Motion:
  - `--duration-fast` 125ms, `--duration-medium` 300ms, `--duration-slow` 700ms;
  - respect `prefers-reduced-motion`.
- Palette, density and radius changes go **through the theme**, never as per-page overrides. If you want a different density or accent, propose it as a theme change.

**Behavioural constraints**
- A secret's value is never included in the page's HTML. The browser fetches it on Reveal, one secret at a time, rate-limited to 60 reveals per minute. Design a loading state and a "too many reveals" state.
- A session expires after 30 minutes of inactivity.
- All screens must work at 1280px and above. Also consider about 900px, where the sidebar collapses to icons. Mobile is a nice-to-have, read-only.
- Accessibility: everything reachable by keyboard, visible focus, labelled icon-only buttons, and no meaning carried by colour alone (diff lines also get a +/− marker).

## 8. Output format

- An interactive prototype covering the screens in section 6, using the theme tokens above. Include a light/dark toggle.
- A one-page **command map** table with these columns: command, where it lives, shortcut, who sees it.
- A short rationale for each major decision, especially removing the radial menu, the history design, and the command palette.
- The Astryx handoff notes described in section 6.6.
