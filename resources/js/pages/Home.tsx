import { Button } from '@astryxdesign/core/Button';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Grid } from '@astryxdesign/core/Grid';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Kbd } from '@astryxdesign/core/Kbd';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import { Timestamp } from '@astryxdesign/core/Timestamp';
import { VStack } from '@astryxdesign/core/VStack';
import { FolderPlusIcon, LockClosedIcon, MagnifyingGlassIcon, PlusIcon } from '@heroicons/react/24/outline';
import { StarIcon } from '@heroicons/react/24/solid';
import { usePage } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import type { ReactNode } from 'react';

import { useShell } from '../commands';
import AppLayout, { PageHeading } from '../layouts/AppLayout';
import { ACCESS_LABELS, canAddPages } from '../lib';
import type { AccessLevel } from '../types';

interface Props {
    recent: { id: string; title: string; path: string | null; at: string; is_edit: boolean }[];
    revealed: { secret: string | null; page: { id: string; title: string }; at: string }[];
    starred: { star_id: number; id: string; title: string; path: string | null }[];
    shared: { id: string; name: string; level: AccessLevel | null; pages: number }[];
}

export default function Home(props: Props) {
    const { folders, name } = usePage().props;
    const mayAddPages = folders.some(canAddPages);

    return (
        <AppLayout title={name} actions={mayAddPages && <NewPageButton />}>
            <PageHeading title="Home" />
            {folders.length === 0 ? <Welcome /> : <Overview {...props} />}
        </AppLayout>
    );
}

function NewPageButton() {
    const shell = useShell();

    return (
        <Button
            label="New page"
            variant="primary"
            icon={<Icon icon={PlusIcon} />}
            tooltip="New page (⌘⌥N)"
            onClick={() => shell.newPage()}
        />
    );
}

function Welcome() {
    const { auth } = usePage().props;
    const shell = useShell();

    return auth.user?.role === 'admin' ? (
        <EmptyState
            icon={<Icon icon={FolderPlusIcon} size="lg" color="secondary" />}
            title="Create your first folder"
            description="Folders hold pages and decide who can read them. Start with one for a team or a project."
            actions={<Button label="New folder" variant="primary" onClick={() => shell.newFolder(null)} />}
        />
    ) : (
        <EmptyState
            icon={<Icon icon={LockClosedIcon} size="lg" color="secondary" />}
            title="Nothing has been shared with you yet"
            description="Ask an admin or a folder's manager to give you access. Folders appear here as soon as they do."
        />
    );
}

function Overview({ recent, revealed, starred, shared }: Props) {
    const shell = useShell();

    return (
        <VStack gap={8}>
            <Button
                label="Find a page or secret"
                icon={<Icon icon={MagnifyingGlassIcon} />}
                variant="secondary"
                size="lg"
                width="100%"
                xstyle={styles.search}
                onClick={shell.openPalette}
            >
                <HStack gap={2} hAlign="between" vAlign="center" xstyle={styles.grow}>
                    <Text color="secondary">Find a page or secret, like “prod db password”</Text>
                    <Kbd keys="mod+k" />
                </HStack>
            </Button>
            <Grid columns={{ minWidth: 320, max: 2 }} gap={10} align="start">
                <VStack gap={8}>
                    <Section title="Recent pages" empty="Pages you open show up here.">
                        {recent.length > 0 && (
                            <List hasDividers edge="flush">
                                {recent.map((page) => (
                                    <ListItem
                                        key={page.id}
                                        href={`/pages/${page.id}`}
                                        label={page.title}
                                        description={page.path ?? undefined}
                                        endContent={
                                            <HStack gap={1} vAlign="center">
                                                <Text type="supporting">
                                                    {page.is_edit ? 'Edited by you,' : 'Viewed'}
                                                </Text>
                                                <Timestamp value={page.at} />
                                            </HStack>
                                        }
                                    />
                                ))}
                            </List>
                        )}
                    </Section>
                    <Section
                        title="Secrets you revealed recently"
                        description="Only you see this list. Values stay masked here."
                        empty="Nothing revealed lately."
                    >
                        {revealed.length > 0 && (
                            <List hasDividers edge="flush">
                                {revealed.map((reveal) => (
                                    <ListItem
                                        key={`${reveal.page.id}:${reveal.secret}:${reveal.at}`}
                                        href={`/pages/${reveal.page.id}`}
                                        startContent={<Icon icon={LockClosedIcon} size="sm" color="secondary" />}
                                        label={
                                            <Text>
                                                <Text type="label">{reveal.secret ?? 'A secret'}</Text>
                                                <Text color="secondary"> in {reveal.page.title}</Text>
                                            </Text>
                                        }
                                        endContent={<Timestamp value={reveal.at} />}
                                    />
                                ))}
                            </List>
                        )}
                    </Section>
                </VStack>
                <VStack gap={8}>
                    <Section title="Starred" empty="Star a page from its ⋯ menu to keep it here.">
                        {starred.length > 0 && (
                            <List edge="flush" density="compact">
                                {starred.map((page) => (
                                    <ListItem
                                        key={page.star_id}
                                        href={`/pages/${page.id}`}
                                        startContent={<Icon icon={StarIcon} size="sm" />}
                                        label={page.title}
                                    />
                                ))}
                            </List>
                        )}
                    </Section>
                    <Section title="Folders shared with you">
                        <List hasDividers edge="flush">
                            {shared.map((folder) => (
                                <ListItem
                                    key={folder.id}
                                    href={`/folders/${folder.id}`}
                                    label={folder.name}
                                    endContent={
                                        <Text type="supporting">
                                            {[
                                                folder.level ? ACCESS_LABELS[folder.level] : 'Admin',
                                                `${folder.pages} ${folder.pages === 1 ? 'page' : 'pages'}`,
                                            ].join(' · ')}
                                        </Text>
                                    }
                                />
                            ))}
                        </List>
                    </Section>
                </VStack>
            </Grid>
        </VStack>
    );
}

function Section({
    title,
    description,
    empty,
    children,
}: {
    title: string;
    description?: string;
    empty?: string;
    children: ReactNode;
}) {
    return (
        <VStack gap={2}>
            <VStack gap={1}>
                <Heading level={5} accessibilityLevel={2}>
                    {title}
                </Heading>
                {description && <Text type="supporting">{description}</Text>}
            </VStack>
            {children || (empty && <Text type="supporting">{empty}</Text>)}
        </VStack>
    );
}

const styles = stylex.create({
    search: {
        justifyContent: 'flex-start',
    },
    grow: {
        flexGrow: 1,
        minWidth: 0,
    },
});
