import { AppShell } from '@astryxdesign/core/AppShell';
import { Avatar } from '@astryxdesign/core/Avatar';
import { Banner } from '@astryxdesign/core/Banner';
import { BreadcrumbItem, Breadcrumbs } from '@astryxdesign/core/Breadcrumbs';
import { Button } from '@astryxdesign/core/Button';
import { Divider } from '@astryxdesign/core/Divider';
import { DropdownMenu, type DropdownMenuItemData } from '@astryxdesign/core/DropdownMenu';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Kbd } from '@astryxdesign/core/Kbd';
import { Layout, LayoutContent, LayoutHeader } from '@astryxdesign/core/Layout';
import { NavIcon } from '@astryxdesign/core/NavIcon';
import {
    SideNav,
    SideNavCollapseButton,
    SideNavHeading,
    SideNavItem,
    SideNavSection,
} from '@astryxdesign/core/SideNav';
import { Text } from '@astryxdesign/core/Text';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import {
    ArrowRightStartOnRectangleIcon,
    BookOpenIcon,
    ClipboardDocumentListIcon,
    CommandLineIcon,
    DocumentDuplicateIcon,
    DocumentPlusIcon,
    DocumentTextIcon,
    EllipsisHorizontalIcon,
    FolderIcon,
    FolderPlusIcon,
    HomeIcon,
    MagnifyingGlassIcon,
    MoonIcon,
    PlusIcon,
    SunIcon,
    TrashIcon,
    UsersIcon,
} from '@heroicons/react/24/outline';
import { DocumentTextIcon as SelectedPageIcon, FolderIcon as SelectedFolderIcon } from '@heroicons/react/24/solid';
import * as stylex from '@stylexjs/stylex';
import type { StyleXStyles } from '@stylexjs/stylex';
import { spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useMemo, useState, useSyncExternalStore } from 'react';

import { useColorMode } from '../colorMode';
import { type Command, type Shell, ShellContext } from '../commands';
import CommandMenu from '../components/CommandMenu';
import NewFolderDialog from '../components/NewFolderDialog';
import NewPageDialog from '../components/NewPageDialog';
import Shortcut from '../components/Shortcut';
import ShortcutsDialog from '../components/ShortcutsDialog';
import { canAddPages, canManage } from '../lib';
import { hideAllSecrets, lastContactAt, markContact, onContact, SESSION_MINUTES } from '../session';
import { useHotkeys } from '../shortcuts';
import type { AuthUser, FolderNode, PageLink } from '../types';

/** A step on the way to this screen. Without an `href` it is a folder. */
export interface Crumb {
    id: string;
    name: string;
    href?: string;
}

interface Props {
    /** The screen's name: the browser tab's title and the last step of the breadcrumbs. */
    title: string;
    /** The steps leading to this screen, outermost first. */
    trail?: Crumb[];
    /** The folder to highlight in the navigation, and where a new page starts out. */
    currentFolderId?: string;
    /** The open page's title as it is being typed, so the navigation follows a rename right away. */
    currentPageTitle?: string;
    /** The screen's main button, and anything that belongs right beside it. One primary at most. */
    actions?: ReactNode;
    /** Everything else the screen offers: the header's ⋯ menu, the palette and the keyboard. */
    commands?: Command[];
    /** Fills the whole content area, for screens that lay out panes of their own. */
    isFlush?: boolean;
    children: ReactNode;
}

export default function AppLayout({
    title,
    trail = [],
    currentFolderId,
    currentPageTitle,
    actions,
    commands = [],
    isFlush = false,
    children,
}: Props) {
    const { name, auth, folders, nav_pages: pages } = usePage().props;
    const { url } = usePage();
    const { toast, toast_action: toastAction } = usePage().flash;
    const showToast = useToast();
    const colorMode = useColorMode();
    const [isPaletteOpen, setIsPaletteOpen] = useState(false);
    const [isShowingShortcuts, setIsShowingShortcuts] = useState(false);
    /** The folder a new page starts in while its dialog is open. */
    const [newPageFolder, setNewPageFolder] = useState<string | null | undefined>(undefined);
    /** Where a new folder starts out while its dialog is open: a folder's id, or null for the top level. */
    const [newFolderParent, setNewFolderParent] = useState<string | null | undefined>(undefined);
    const isCollapsed = useSyncExternalStore(
        subscribe,
        () => navCollapsed,
        () => false,
    );
    const currentPageId = url.startsWith('/pages/') ? url.split(/[/?#]/)[2] : undefined;
    const isAdmin = auth.user?.role === 'admin';
    const mayAddPages = folders.some(canAddPages);
    const mayAddFolders = isAdmin || folders.some(canManage);
    const isDark = colorMode.mode === 'dark';

    useEffect(() => {
        if (!toast) {
            return;
        }

        showToast({
            body: toast,
            endContent: toastAction && (
                <Button
                    label={toastAction.label}
                    variant="secondary"
                    size="sm"
                    onClick={() => router.post(toastAction.href)}
                />
            ),
        });
    }, [toast, toastAction, showToast]);

    const shell = useMemo<Shell>(
        () => ({
            openPalette: () => setIsPaletteOpen(true),
            newPage: (folderId) => setNewPageFolder(folderId ?? null),
            newFolder: (parentId) => setNewFolderParent(parentId),
        }),
        [],
    );

    const create: Command[] = [
        ...(mayAddPages
            ? [
                  {
                      id: 'new-page',
                      label: 'New page…',
                      icon: DocumentPlusIcon,
                      shortcut: 'mod+alt+n',
                      run: () => setNewPageFolder(currentFolderId ?? null),
                  },
              ]
            : []),
        ...(mayAddFolders
            ? [
                  {
                      id: 'new-folder',
                      label: 'New folder…',
                      icon: FolderPlusIcon,
                      run: () => setNewFolderParent(currentFolderId ?? null),
                  },
              ]
            : []),
    ];

    const goTo: Command[] = [
        { id: 'home', label: 'Home', icon: HomeIcon, shortcut: 'g h', run: () => router.visit('/') },
        {
            id: 'templates',
            label: 'Templates',
            icon: DocumentDuplicateIcon,
            shortcut: 'g t',
            run: () => router.visit('/templates'),
        },
        ...(isAdmin || mayAddPages
            ? [{ id: 'trash', label: 'Trash', icon: TrashIcon, shortcut: 'g x', run: () => router.visit('/trash') }]
            : []),
        ...(isAdmin
            ? [
                  { id: 'team', label: 'Team', icon: UsersIcon, shortcut: 'g m', run: () => router.visit('/users') },
                  {
                      id: 'audit',
                      label: 'Audit log',
                      icon: ClipboardDocumentListIcon,
                      shortcut: 'g a',
                      run: () => router.visit('/audit-events'),
                  },
              ]
            : []),
        {
            id: 'color-mode',
            label: isDark ? 'Switch to light mode' : 'Switch to dark mode',
            icon: isDark ? SunIcon : MoonIcon,
            run: colorMode.toggle,
        },
        {
            id: 'shortcuts',
            label: 'Keyboard shortcuts',
            icon: CommandLineIcon,
            shortcut: '?',
            run: () => setIsShowingShortcuts(true),
        },
        { id: 'logout', label: 'Log out', icon: ArrowRightStartOnRectangleIcon, run: () => router.post('/logout') },
    ];

    const isDialogOpen =
        isPaletteOpen || isShowingShortcuts || newPageFolder !== undefined || newFolderParent !== undefined;

    useHotkeys([
        { keys: 'mod+k', run: () => setIsPaletteOpen((open) => !open) },
        { keys: '/', run: () => setIsPaletteOpen(true), isEnabled: !isDialogOpen },
        { keys: 'mod+\\', run: () => setNavCollapsed(!navCollapsed) },
        ...[...commands, ...create, ...goTo]
            .filter((command) => command.shortcut && !command.isDisabled)
            .map((command) => ({
                keys: command.shortcut as string,
                run: command.run,
                isEnabled: !isDialogOpen,
            })),
    ]);

    const menu = commands.filter((command) => command.isInMenu !== false);
    const menuItem = (command: Command): DropdownMenuItemData => ({
        id: command.id,
        label: command.label,
        icon: command.icon ? <Icon icon={command.icon} /> : undefined,
        description: command.description,
        isDisabled: command.isDisabled,
        variant: command.isDestructive ? 'destructive' : 'default',
        endContent: command.shortcut ? <Shortcut keys={command.shortcut} /> : undefined,
        onClick: command.run,
    });
    const safe = menu.filter((command) => !command.isDestructive).map(menuItem);
    const destructive = menu.filter((command) => command.isDestructive).map(menuItem);

    return (
        <ShellContext.Provider value={shell}>
            <AppShell
                contentPadding={0}
                sideNav={
                    <SideNav
                        collapsible={{ isCollapsed, onCollapsedChange: setNavCollapsed, hasButton: false }}
                        xstyle={styles.navMotion as unknown as StyleXStyles}
                        header={
                            <SideNavHeading
                                heading={name}
                                headingHref="/"
                                icon={<NavIcon icon={<Icon icon={BookOpenIcon} size="sm" />} />}
                                headerEndContent={<SideNavCollapseButton />}
                            />
                        }
                        topContent={
                            isCollapsed ? (
                                <VStack gap={1} hAlign="center">
                                    <SideNavCollapseButton />
                                    <Button
                                        label="Search or run a command"
                                        tooltip="Search or run a command (⌘K)"
                                        icon={<Icon icon={MagnifyingGlassIcon} />}
                                        isIconOnly
                                        variant="ghost"
                                        onClick={() => setIsPaletteOpen(true)}
                                    />
                                </VStack>
                            ) : (
                                <Button
                                    label="Search or run a command"
                                    icon={<Icon icon={MagnifyingGlassIcon} />}
                                    variant="secondary"
                                    width="100%"
                                    xstyle={styles.search}
                                    onClick={() => setIsPaletteOpen(true)}
                                >
                                    <HStack gap={2} hAlign="between" vAlign="center" xstyle={styles.searchText}>
                                        <Text type="supporting" maxLines={1}>
                                            Search or run a command
                                        </Text>
                                        <Kbd keys="mod+k" />
                                    </HStack>
                                </Button>
                            )
                        }
                        footer={
                            <VStack gap={1}>
                                {(isAdmin || mayAddPages) && (
                                    <SideNavItem
                                        label="Trash"
                                        icon={TrashIcon}
                                        href="/trash"
                                        size="sm"
                                        isSelected={url.startsWith('/trash')}
                                    />
                                )}
                                {isAdmin && (
                                    <SideNavItem
                                        label="Team"
                                        icon={UsersIcon}
                                        href="/users"
                                        size="sm"
                                        isSelected={url.startsWith('/users')}
                                    />
                                )}
                                {isAdmin && (
                                    <SideNavItem
                                        label="Audit log"
                                        icon={ClipboardDocumentListIcon}
                                        href="/audit-events"
                                        size="sm"
                                        isSelected={url.startsWith('/audit-events')}
                                    />
                                )}
                                <Divider />
                                {auth.user && (
                                    <AccountRow
                                        user={auth.user}
                                        isCollapsed={isCollapsed}
                                        onShowShortcuts={() => setIsShowingShortcuts(true)}
                                    />
                                )}
                            </VStack>
                        }
                    >
                        <SideNavSection title="Workspace" isHeaderHidden>
                            <SideNavItem label="Home" icon={HomeIcon} href="/" isSelected={url === '/'} />
                            <SideNavItem
                                label="Templates"
                                icon={DocumentDuplicateIcon}
                                href="/templates"
                                isSelected={url.startsWith('/templates')}
                            />
                        </SideNavSection>
                        {(folders.length > 0 || isAdmin) && (
                            <SideNavSection
                                title="Folders"
                                endContent={
                                    (mayAddPages || isAdmin) && (
                                        <Button
                                            label={mayAddPages ? 'New page' : 'New folder'}
                                            tooltip={mayAddPages ? 'New page (⌘⌥N)' : 'New folder'}
                                            variant="ghost"
                                            size="sm"
                                            isIconOnly
                                            icon={<Icon icon={PlusIcon} />}
                                            onClick={() =>
                                                mayAddPages
                                                    ? setNewPageFolder(currentFolderId ?? null)
                                                    : setNewFolderParent(null)
                                            }
                                        />
                                    )
                                }
                            >
                                <FolderTree
                                    folders={folders}
                                    pages={pages}
                                    currentId={currentFolderId}
                                    currentPageId={currentPageId}
                                    currentPageTitle={currentPageTitle}
                                />
                            </SideNavSection>
                        )}
                    </SideNav>
                }
            >
                <Layout
                    height="fill"
                    contentWidth={isFlush ? undefined : 1040}
                    header={
                        <LayoutHeader padding={2} hasDivider>
                            <HStack gap={2} hAlign="between" vAlign="center" xstyle={styles.header}>
                                <Breadcrumbs variant="supporting">
                                    {trail.map((crumb) => (
                                        <BreadcrumbItem
                                            key={crumb.id}
                                            href={crumb.href ?? `/folders/${crumb.id}`}
                                            isCurrent={false}
                                        >
                                            {crumb.name}
                                        </BreadcrumbItem>
                                    ))}
                                    <BreadcrumbItem isCurrent>{title}</BreadcrumbItem>
                                </Breadcrumbs>
                                <HStack gap={2} vAlign="center">
                                    {actions}
                                    {menu.length > 0 && (
                                        <DropdownMenu
                                            button={{
                                                label: 'More actions',
                                                tooltip: 'More actions',
                                                icon: <Icon icon={EllipsisHorizontalIcon} />,
                                                isIconOnly: true,
                                                variant: 'secondary',
                                            }}
                                            hasChevron={false}
                                            alignment="end"
                                            menuWidth={280}
                                            items={[
                                                ...safe,
                                                ...(safe.length > 0 && destructive.length > 0
                                                    ? [{ type: 'divider' as const }]
                                                    : []),
                                                ...destructive,
                                            ]}
                                        />
                                    )}
                                </HStack>
                            </HStack>
                        </LayoutHeader>
                    }
                    content={
                        isFlush ? (
                            <LayoutContent padding={0} xstyle={styles.flush}>
                                <SessionWarning />
                                {children}
                            </LayoutContent>
                        ) : (
                            <LayoutContent padding={8}>
                                <VStack gap={6} xstyle={styles.column}>
                                    <SessionWarning />
                                    {children}
                                </VStack>
                            </LayoutContent>
                        )
                    }
                />
                <CommandMenu
                    isOpen={isPaletteOpen}
                    onOpenChange={setIsPaletteOpen}
                    commands={commands}
                    create={create}
                    goTo={goTo}
                />
                <ShortcutsDialog isOpen={isShowingShortcuts} onOpenChange={setIsShowingShortcuts} />
                <NewPageDialog
                    key={`page:${newPageFolder ?? 'any'}`}
                    isOpen={newPageFolder !== undefined}
                    onOpenChange={(open) => !open && setNewPageFolder(undefined)}
                    folderId={newPageFolder ?? undefined}
                />
                <NewFolderDialog
                    key={`folder:${newFolderParent ?? 'top'}`}
                    isOpen={newFolderParent !== undefined}
                    onOpenChange={(open) => !open && setNewFolderParent(undefined)}
                    parentId={newFolderParent ?? null}
                />
            </AppShell>
        </ShellContext.Provider>
    );
}

/** A screen's big title, with a line under it saying what the screen is for. */
export function PageHeading({ title, description }: { title: ReactNode; description?: ReactNode }) {
    return (
        <VStack gap={2}>
            <Heading level={2} accessibilityLevel={1}>
                {title}
            </Heading>
            {description && <Text type="supporting">{description}</Text>}
        </VStack>
    );
}

function AccountRow({
    user,
    isCollapsed,
    onShowShortcuts,
}: {
    user: AuthUser;
    isCollapsed: boolean;
    onShowShortcuts: () => void;
}) {
    const colorMode = useColorMode();
    const isDark = colorMode.mode === 'dark';
    const toggle = (
        <Button
            label={isDark ? 'Switch to light mode' : 'Switch to dark mode'}
            tooltip={isDark ? 'Light mode' : 'Dark mode'}
            icon={<Icon icon={isDark ? SunIcon : MoonIcon} />}
            isIconOnly
            variant="ghost"
            size="sm"
            onClick={colorMode.toggle}
        />
    );
    const menu = (
        <DropdownMenu
            placement="above"
            hasChevron={false}
            button={{
                label: user.name,
                icon: <Avatar name={user.name} size="sm" tooltip={false} />,
                isIconOnly: isCollapsed,
                tooltip: isCollapsed ? user.name : undefined,
                variant: 'ghost',
                width: isCollapsed ? undefined : '100%',
                xstyle: isCollapsed ? undefined : styles.account,
                children: isCollapsed ? undefined : (
                    <VStack gap={0} xstyle={styles.accountText}>
                        <Text type="label" maxLines={1}>
                            {user.name}
                        </Text>
                        <Text type="supporting" maxLines={1}>
                            {user.email}
                        </Text>
                    </VStack>
                ),
            }}
            items={[
                {
                    label: 'Keyboard shortcuts',
                    icon: <Icon icon={CommandLineIcon} />,
                    endContent: <Kbd keys="?" />,
                    onClick: onShowShortcuts,
                },
                { type: 'divider' },
                {
                    label: 'Log out',
                    icon: <Icon icon={ArrowRightStartOnRectangleIcon} />,
                    onClick: () => router.post('/logout'),
                },
            ]}
        />
    );

    return isCollapsed ? (
        <VStack gap={1} hAlign="center">
            {toggle}
            {menu}
        </VStack>
    ) : (
        <HStack gap={1} vAlign="center">
            {menu}
            {toggle}
        </HStack>
    );
}

/** Warns two minutes before a quiet session ends, hiding revealed values as it does. */
function SessionWarning() {
    const [minutesLeft, setMinutesLeft] = useState<number | null>(null);

    useEffect(() => {
        const check = () => {
            const left = SESSION_MINUTES - (Date.now() - lastContactAt()) / 60_000;
            setMinutesLeft(left <= 2 ? Math.max(0, Math.ceil(left)) : null);
        };
        const stopRouter = router.on('finish', markContact);
        const stopContact = onContact(check);
        const timer = setInterval(check, 10_000);

        return () => {
            stopRouter();
            stopContact();
            clearInterval(timer);
        };
    }, []);

    useEffect(() => {
        if (minutesLeft !== null) {
            hideAllSecrets();
        }
    }, [minutesLeft]);

    if (minutesLeft === null) {
        return null;
    }

    if (minutesLeft === 0) {
        return (
            <Banner
                status="error"
                title="You’ve been signed out after 30 quiet minutes."
                description="Unsaved changes stay in this tab. Sign in again in another tab, then save here."
                collapsible={false}
            />
        );
    }

    return (
        <Banner
            status="warning"
            title={`You’ll be signed out in ${minutesLeft === 1 ? 'a minute' : `${minutesLeft} minutes`}.`}
            description="Unsaved changes stay in this tab. Revealed values are hidden."
            collapsible={false}
            endContent={
                <Button
                    label="Stay signed in"
                    size="sm"
                    variant="secondary"
                    onClick={() => router.reload({ only: ['auth'] })}
                />
            }
        />
    );
}

// Folders open and close at an even pace in the navigation, rather than the theme's quick snap.
// The opening group isn't a theme target, so the motion tokens are set on the navigation alone. Astryx types
// xstyle as plain CSS properties, which leaves out custom properties, hence the cast.
const styles = stylex.create({
    header: {
        minHeight: spacingVars['--spacing-8'],
    },
    column: {
        paddingBlockEnd: spacingVars['--spacing-12'],
    },
    flush: {
        display: 'flex',
        flexDirection: 'column',
        minHeight: 0,
    },
    search: {
        justifyContent: 'flex-start',
    },
    searchText: {
        flexGrow: 1,
        minWidth: 0,
    },
    // The name sits at the start of the row, like the navigation items above it.
    account: {
        justifyContent: 'flex-start',
        flexGrow: 1,
        minWidth: 0,
        height: 'auto',
        paddingBlock: spacingVars['--spacing-1'],
    },
    accountText: {
        alignItems: 'flex-start',
        minWidth: 0,
    },
    navMotion: {
        '--duration-medium': '320ms',
        '--ease-standard': 'cubic-bezier(0.4, 0, 0.2, 1)',
    },
});

// Every screen renders its own layout, so what the user opened or closed in the navigation is remembered
// here rather than in component state, which a change of screen would throw away.
let navCollapsed = false;
const collapsedByUser = new Map<string, boolean>();
const listeners = new Set<() => void>();
let changes = 0;

function setCollapsed(id: string, isCollapsed: boolean) {
    collapsedByUser.set(id, isCollapsed);
    changes += 1;
    listeners.forEach((notify) => notify());
}

function setNavCollapsed(isCollapsed: boolean) {
    navCollapsed = isCollapsed;
    listeners.forEach((notify) => notify());
}

function subscribe(notify: () => void) {
    listeners.add(notify);

    return () => listeners.delete(notify);
}

function FolderTree({
    folders,
    pages,
    currentId,
    currentPageId,
    currentPageTitle,
}: {
    folders: FolderNode[];
    pages: PageLink[];
    currentId?: string;
    currentPageId?: string;
    currentPageTitle?: string;
}) {
    useSyncExternalStore(
        subscribe,
        () => changes,
        () => 0,
    );

    const byId = new Map(folders.map((folder) => [folder.id, folder]));

    // The folders on the way down to the current one start out open.
    const onPath = new Set<string>();
    for (let folder = currentId ? byId.get(currentId) : undefined; folder;) {
        onPath.add(folder.id);
        folder = folder.parent_id ? byId.get(folder.parent_id) : undefined;
    }

    const branch = (folder: FolderNode): ReactNode => {
        const children = folders.filter((child) => child.parent_id === folder.id);
        const inside = pages.filter((page) => page.folder_id === folder.id);
        const items = [
            ...children.map(branch),
            ...inside.map((page) => (
                <SideNavItem
                    key={page.id}
                    label={(page.id === currentPageId && currentPageTitle?.trim()) || page.title}
                    href={`/pages/${page.id}`}
                    icon={DocumentTextIcon}
                    selectedIcon={SelectedPageIcon}
                    isSelected={page.id === currentPageId}
                    size="sm"
                />
            )),
            ...(folder.more_pages > 0
                ? [
                      <SideNavItem
                          key={`${folder.id}:more`}
                          label={`${folder.more_pages} more…`}
                          href={`/folders/${folder.id}`}
                          icon={EllipsisHorizontalIcon}
                          size="sm"
                      />,
                  ]
                : []),
        ];

        return (
            <SideNavItem
                key={folder.id}
                label={folder.name}
                href={`/folders/${folder.id}`}
                icon={FolderIcon}
                selectedIcon={SelectedFolderIcon}
                isSelected={folder.id === currentId && currentPageId === undefined}
                collapsible={
                    items.length > 0 && {
                        isCollapsed: collapsedByUser.get(folder.id) ?? !onPath.has(folder.id),
                        onCollapsedChange: (isCollapsed) => setCollapsed(folder.id, isCollapsed),
                    }
                }
            >
                {items.length > 0 ? items : undefined}
            </SideNavItem>
        );
    };

    // A member's tree starts wherever their access does, which need not be the top level.
    return folders.filter((folder) => !folder.parent_id || !byId.has(folder.parent_id)).map(branch);
}
