import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Avatar } from '@astryxdesign/core/Avatar';
import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Link } from '@astryxdesign/core/Link';
import { List, ListItem } from '@astryxdesign/core/List';
import { Markdown } from '@astryxdesign/core/Markdown';
import { SegmentedControl, SegmentedControlItem } from '@astryxdesign/core/SegmentedControl';
import { Selector } from '@astryxdesign/core/Selector';
import { Switch } from '@astryxdesign/core/Switch';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { borderVars, colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import {
    ArrowLeftIcon,
    ArrowRightIcon,
    ArrowUturnLeftIcon,
    LockClosedIcon,
    PencilIcon,
    VariableIcon,
} from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { Fragment, useMemo, useState } from 'react';

import type { Command } from '../../commands';
import { send } from '../../components/editor/api';
import { useReveal } from '../../components/editor/reveal';
import SecretHistoryDialog from '../../components/editor/SecretHistoryDialog';
import { secretPlugin } from '../../components/editor/secretSyntax';
import { type SecretKind, SecretsContext, type SecretsContextValue } from '../../components/editor/SecretsContext';
import AppLayout from '../../layouts/AppLayout';
import { type DiffLine, dayLabel, diffLines, formatDate, timeOf } from '../../lib';
import type { FolderSummary } from '../../types';

interface Revision {
    id: string;
    number: number;
    title: string;
    created_at: string;
    created_by: string | null;
    /** What the save did, such as “Changed Superuser password”. */
    summary: string;
    /** The secrets this save gave a new value. */
    changed_secrets: string[];
}

interface Shown {
    id: string;
    number: number;
    title: string;
    body: string;
    created_at: string;
    created_by: string | null;
    is_current: boolean;
}

/** The value a secret held at one end of the comparison. */
interface Held {
    version_id: string;
    set_at: string;
    /** A variable's value. A secret's waits to be revealed. */
    value: string | null;
}

interface Secret {
    id: string;
    kind: SecretKind;
    label: string;
    is_deleted: boolean;
    from: Held | null;
    to: Held | null;
    /** The first save after the selected one that gave the secret another value. */
    replaced_in: number | null;
}

interface Props {
    page: { id: string; title: string; revision: number };
    folder: FolderSummary;
    ancestors: FolderSummary[];
    /** Every save of the page, newest first. */
    revisions: Revision[];
    /** The save the user opened. */
    selected: Shown;
    /** The two ends of the comparison: one of them is the selected save. */
    from: Shown;
    to: Shown;
    secrets: Secret[];
    /** The secret the history was opened for, which narrows the list to the saves that changed it. */
    focus_secret: string | null;
    can: { restore: boolean };
}

/** How many saves the list shows before “Show older versions”. */
const FIRST = 8;

const SECRET_LINE = /^\{\{secret ([0-9a-f-]{36})\}\}\s*$/;

const styles = stylex.create({
    panes: {
        flexGrow: 1,
        minHeight: 0,
        alignItems: 'stretch',
    },
    list: {
        flexShrink: 0,
        width: `calc(${spacingVars['--spacing-12']} * 6)`,
        overflowY: 'auto',
        padding: spacingVars['--spacing-4'],
        borderInlineEndColor: colorVars['--color-border'],
        borderInlineEndStyle: 'solid',
        borderInlineEndWidth: borderVars['--border-width'],
    },
    main: {
        flexGrow: 1,
        minWidth: 0,
        overflowY: 'auto',
        padding: spacingVars['--spacing-6'],
    },
    diff: {
        overflow: 'hidden',
    },
    line: {
        whiteSpace: 'pre-wrap',
        wordBreak: 'break-word',
        paddingBlock: spacingVars['--spacing-1'],
        paddingInline: spacingVars['--spacing-3'],
    },
    kept: {
        backgroundColor: colorVars['--color-background-surface'],
    },
    folded: {
        paddingBlock: spacingVars['--spacing-1'],
        paddingInline: spacingVars['--spacing-3'],
    },
    added: {
        backgroundColor: colorVars['--color-success-muted'],
        color: colorVars['--color-on-success-muted'],
    },
    removed: {
        backgroundColor: colorVars['--color-error-muted'],
        color: colorVars['--color-on-error-muted'],
    },
    changed: {
        backgroundColor: colorVars['--color-warning-muted'],
        color: colorVars['--color-on-warning-muted'],
    },
    grow: {
        flexGrow: 1,
        minWidth: 0,
    },
});

export default function History(props: Props) {
    const { page, folder, ancestors, revisions, selected, from, to, secrets, focus_secret: focus, can } = props;
    const [view, setView] = useState<'changes' | 'as-it-was'>('changes');
    const [isConfirming, setIsConfirming] = useState(false);
    const [historyOf, setHistoryOf] = useState<string | null>(null);
    const backToPage = () => router.visit(`/pages/${page.id}`);
    const canRestore = can.restore && !selected.is_current;

    const commands: Command[] = [
        {
            id: 'back',
            label: 'Back to the page',
            icon: ArrowLeftIcon,
            shortcut: 'escape',
            isInMenu: false,
            isDisabled: isConfirming || historyOf !== null,
            run: backToPage,
        },
        ...(canRestore
            ? [
                  {
                      id: 'restore',
                      label: `Restore version ${selected.number}…`,
                      icon: ArrowUturnLeftIcon,
                      isInMenu: false,
                      run: () => setIsConfirming(true),
                  },
              ]
            : []),
        {
            id: 'changes',
            label: view === 'changes' ? `Show version ${selected.number} as it was` : 'Show the changes',
            isInMenu: false,
            run: () => setView(view === 'changes' ? 'as-it-was' : 'changes'),
        },
    ];

    return (
        <AppLayout
            title="History"
            trail={[...ancestors, folder, { id: page.id, name: page.title, href: `/pages/${page.id}` }]}
            currentFolderId={folder.id}
            commands={commands}
            isFlush
            actions={
                <>
                    <Button label="Back to page" variant="ghost" tooltip="Back to page (Esc)" onClick={backToPage} />
                    {canRestore && (
                        <Button
                            label={`Restore version ${selected.number}…`}
                            icon={<Icon icon={ArrowUturnLeftIcon} />}
                            variant="primary"
                            onClick={() => setIsConfirming(true)}
                        />
                    )}
                </>
            }
        >
            <HStack gap={0} xstyle={styles.panes}>
                <Versions
                    revisions={revisions}
                    selected={selected}
                    from={from}
                    to={to}
                    focus={focus}
                    secrets={secrets}
                />
                <VStack gap={5} xstyle={styles.main}>
                    <HStack gap={3} hAlign="between" vAlign="center" wrap="wrap">
                        <Ends revisions={revisions} from={from} to={to} focus={focus} />
                        <SegmentedControl
                            label="Show"
                            value={view}
                            onChange={(next) => setView(next as 'changes' | 'as-it-was')}
                            size="sm"
                        >
                            <SegmentedControlItem value="changes" label="Changes" />
                            <SegmentedControlItem value="as-it-was" label={`Version ${selected.number} as it was`} />
                        </SegmentedControl>
                    </HStack>
                    {view === 'changes' ? (
                        <Changes {...props} onShowValues={setHistoryOf} />
                    ) : (
                        <AsItWas selected={selected} from={from} secrets={secrets} onShowValues={setHistoryOf} />
                    )}
                </VStack>
            </HStack>
            <SecretHistoryDialog
                secret={(() => {
                    const secret = secrets.find((each) => each.id === historyOf);

                    return secret ? { id: secret.id, kind: secret.kind, label: secret.label, value: null } : null;
                })()}
                canUpdate={can.restore}
                onClose={() => setHistoryOf(null)}
                onRestored={() => router.reload()}
            />
            <AlertDialog
                isOpen={isConfirming}
                onOpenChange={setIsConfirming}
                title={`Restore version ${selected.number}?`}
                description={`It’s saved as a new version on top of the current one, with the text and secret values it had. Nothing is lost: the current version stays in the history.`}
                actionLabel={`Restore version ${selected.number}`}
                actionVariant="primary"
                onAction={() => router.post(`/revisions/${selected.id}/restores`)}
            />
        </AppLayout>
    );
}

/** Where a save of the page opens, keeping the secret the history was narrowed to. */
function revisionUrl(id: string, focus: string | null, to?: number) {
    const query = new URLSearchParams();

    if (to !== undefined) {
        query.set('to', String(to));
    }

    if (focus) {
        query.set('secret', focus);
    }

    const search = query.toString();

    return `/revisions/${id}${search ? `?${search}` : ''}`;
}

function Versions({
    revisions,
    selected,
    from,
    to,
    focus,
    secrets,
}: Pick<Props, 'revisions' | 'selected' | 'from' | 'to' | 'secrets'> & { focus: string | null }) {
    const [author, setAuthor] = useState('');
    const [onlySecrets, setOnlySecrets] = useState(focus !== null);
    const [isShowingAll, setIsShowingAll] = useState(false);
    const focused = secrets.find((secret) => secret.id === focus);

    const matching = revisions.filter(
        (revision) =>
            (author.trim() === '' || (revision.created_by ?? '').toLowerCase().includes(author.trim().toLowerCase())) &&
            (!onlySecrets ||
                (focus ? revision.changed_secrets.includes(focus) : revision.changed_secrets.length > 0) ||
                revision.id === selected.id),
    );
    const shown = isShowingAll ? matching : matching.slice(0, FIRST);
    const days = shown.reduce<{ day: string; revisions: Revision[] }[]>((groups, revision) => {
        const day = dayLabel(revision.created_at);
        const last = groups.at(-1);

        if (last?.day === day) {
            last.revisions.push(revision);
        } else {
            groups.push({ day, revisions: [revision] });
        }

        return groups;
    }, []);

    return (
        <VStack gap={4} xstyle={styles.list}>
            <Heading level={4} accessibilityLevel={1}>
                {revisions.length} {revisions.length === 1 ? 'version' : 'versions'}
            </Heading>
            <VStack gap={3}>
                <TextInput
                    label="Filter by author"
                    isLabelHidden
                    placeholder="Filter by author"
                    startIcon="search"
                    value={author}
                    onChange={setAuthor}
                    width="100%"
                />
                <Switch
                    label={
                        focused ? `Only versions that changed ${focused.label}` : 'Only versions that changed a secret'
                    }
                    value={onlySecrets}
                    onChange={setOnlySecrets}
                    size="sm"
                />
            </VStack>
            {days.length === 0 && <Text type="supporting">No versions match.</Text>}
            {days.map((group) => (
                <VStack key={group.day} gap={1}>
                    <Text type="label" color="secondary">
                        {group.day}
                    </Text>
                    <List density="compact" edge="outset">
                        {group.revisions.map((revision) => (
                            <ListItem
                                key={revision.id}
                                href={revisionUrl(revision.id, focus)}
                                isSelected={revision.id === selected.id}
                                align="first-line"
                                startContent={<Avatar name={revision.created_by ?? '?'} size="sm" tooltip={false} />}
                                label={
                                    <HStack gap={2} vAlign="center">
                                        <Text type="label">Version {revision.number}</Text>
                                        <Text type="supporting">{timeOf(revision.created_at)}</Text>
                                    </HStack>
                                }
                                description={
                                    <VStack gap={0}>
                                        <Text type="supporting">{revision.created_by ?? 'Someone since removed'}</Text>
                                        <Text type="supporting">{revision.summary}</Text>
                                    </VStack>
                                }
                                endContent={
                                    <Text type="supporting">
                                        {revision.number === revisions[0]?.number
                                            ? 'Current'
                                            : revision.id === from.id || revision.id === to.id
                                              ? 'Comparing'
                                              : ''}
                                    </Text>
                                }
                            />
                        ))}
                    </List>
                </VStack>
            ))}
            {matching.length > shown.length && (
                <HStack>
                    <Button
                        label={`Show ${matching.length - shown.length} older ${matching.length - shown.length === 1 ? 'version' : 'versions'}`}
                        variant="secondary"
                        size="sm"
                        onClick={() => setIsShowingAll(true)}
                    />
                </HStack>
            )}
        </VStack>
    );
}

/** The two saves being compared, each one picked from the list of saves. */
function Ends({ revisions, from, to, focus }: Pick<Props, 'revisions' | 'from' | 'to'> & { focus: string | null }) {
    const options = revisions.map((revision, index) => ({
        value: String(revision.number),
        label: index === 0 ? `Current · version ${revision.number}` : `Version ${revision.number}`,
    }));
    const idOf = (number: string) => revisions.find((revision) => String(revision.number) === number)?.id;

    return (
        <HStack gap={2} vAlign="center" wrap="wrap">
            <Text type="supporting">Compare</Text>
            <Selector
                label="From"
                isLabelHidden
                size="sm"
                options={options}
                value={String(from.number)}
                onChange={(number) => {
                    const id = number && idOf(number);

                    if (id) {
                        router.visit(revisionUrl(id, focus, to.number));
                    }
                }}
            />
            <Icon icon={ArrowRightIcon} size="sm" color="secondary" />
            <Selector
                label="To"
                isLabelHidden
                size="sm"
                options={options}
                value={String(to.number)}
                onChange={(number) => number && router.visit(revisionUrl(from.id, focus, Number(number)))}
            />
        </HStack>
    );
}

type Row =
    | { kind: 'line'; change: DiffLine['change']; text: string }
    | { kind: 'folded'; count: number }
    | { kind: 'secret'; change: DiffLine['change'] | 'changed'; secret: Secret | undefined };

function Changes({ revisions, from, to, secrets, onShowValues }: Props & { onShowValues: (id: string) => void }) {
    const rows = useMemo(() => {
        const byId = new Map(secrets.map((secret) => [secret.id, secret]));
        const lines = diffLines(from.body, to.body);

        return fold(
            lines.map((line): Row => {
                const id = SECRET_LINE.exec(line.text)?.[1];

                if (!id) {
                    return { kind: 'line', change: line.change, text: line.text };
                }

                const secret = byId.get(id);
                const isChanged = line.change === 'kept' && secret?.from?.version_id !== secret?.to?.version_id;

                return { kind: 'secret', change: isChanged ? 'changed' : line.change, secret };
            }),
        );
    }, [from.body, to.body, secrets]);

    if (from.id === to.id) {
        return <Text color="secondary">This is the first version, so there is nothing before it to compare with.</Text>;
    }

    const count = (test: (row: Row) => boolean) => rows.filter(test).length;
    const added = count((row) => row.kind === 'line' && row.change === 'added');
    const removed = count((row) => row.kind === 'line' && row.change === 'removed');
    const changedSecrets = count((row) => row.kind === 'secret' && row.change === 'changed');
    const addedSecrets = count((row) => row.kind === 'secret' && row.change === 'added');
    const removedSecrets = count((row) => row.kind === 'secret' && row.change === 'removed');
    const stats = [
        (added > 0 || removed > 0) && `${added} ${added === 1 ? 'line' : 'lines'} added, ${removed} removed`,
        changedSecrets > 0 && `${changedSecrets} secret ${changedSecrets === 1 ? 'value' : 'values'} changed`,
        addedSecrets > 0 && `${addedSecrets} ${addedSecrets === 1 ? 'secret' : 'secrets'} added`,
        removedSecrets > 0 && `${removedSecrets} ${removedSecrets === 1 ? 'secret' : 'secrets'} removed`,
    ].filter(Boolean);
    const renamedIn = revisions
        .filter((revision) => revision.number > from.number && revision.number <= to.number)
        .reverse()
        .find((revision, index, list) => revision.title !== (list[index - 1]?.title ?? from.title));

    const changedIn = (secret: Secret) =>
        [...revisions]
            .reverse()
            .find(
                (revision) =>
                    revision.number > from.number &&
                    revision.number <= to.number &&
                    revision.changed_secrets.includes(secret.id),
            );

    return (
        <VStack gap={4}>
            <Text type="supporting">
                {stats.length > 0 ? stats.join(' · ') : 'The text and secrets are the same in both versions.'}
            </Text>
            {from.title !== to.title && (
                <Banner
                    status="info"
                    icon={<Icon icon={PencilIcon} size="sm" />}
                    title={
                        <Text type="inherit">
                            Title renamed{renamedIn ? ` in version ${renamedIn.number}` : ''}:{' '}
                            <Text type="inherit" hasStrikethrough>
                                {from.title}
                            </Text>{' '}
                            → <Text type="label">{to.title}</Text>
                        </Text>
                    }
                    collapsible={false}
                />
            )}
            {stats.length > 0 && (
                <Card variant="muted" padding={0} width="100%" xstyle={styles.diff}>
                    <VStack gap={0}>
                        {rows.map((row, index) => (
                            // Rows repeat, so their place in the list is what tells them apart.
                            <Fragment key={index}>
                                {row.kind === 'folded' ? (
                                    <Text type="supporting" display="block" xstyle={styles.folded}>
                                        ⋯ {row.count} unchanged {row.count === 1 ? 'line' : 'lines'}
                                    </Text>
                                ) : row.kind === 'line' ? (
                                    <Text
                                        type="code"
                                        display="block"
                                        xstyle={[
                                            styles.line,
                                            row.change === 'kept' && styles.kept,
                                            row.change === 'added' && styles.added,
                                            row.change === 'removed' && styles.removed,
                                        ]}
                                    >
                                        {`${row.change === 'added' ? '+ ' : row.change === 'removed' ? '− ' : '  '}${row.text}`}
                                    </Text>
                                ) : (
                                    <SecretRow
                                        row={row}
                                        from={from}
                                        to={to}
                                        changedIn={row.secret && changedIn(row.secret)}
                                        onShowValues={onShowValues}
                                    />
                                )}
                            </Fragment>
                        ))}
                    </VStack>
                </Card>
            )}
            <SecretsAt
                title={`Secrets in version ${from.number}`}
                description={`Revealing shows the value each secret held when version ${from.number} was saved. Reveals are logged.`}
                side="from"
                secrets={secrets}
                onShowValues={onShowValues}
            />
        </VStack>
    );
}

/** A secret's line in the changes. One that kept its place but changed its value says so, with each value a reveal away. */
function SecretRow({
    row,
    from,
    to,
    changedIn,
    onShowValues,
}: {
    row: Extract<Row, { kind: 'secret' }>;
    from: Shown;
    to: Shown;
    changedIn: Revision | undefined;
    onShowValues: (id: string) => void;
}) {
    const { secret, change } = row;
    const name = secret ? `${secret.kind === 'variable' ? 'Variable' : 'Secret'}: ${secret.label}` : 'A deleted secret';

    if (change !== 'changed' || !secret) {
        return (
            <Text
                type="code"
                display="block"
                xstyle={[
                    styles.line,
                    change === 'kept' && styles.kept,
                    change === 'added' && styles.added,
                    change === 'removed' && styles.removed,
                ]}
            >
                {`${change === 'added' ? '+ ' : change === 'removed' ? '− ' : '  '}${name}`}
                {change === 'added' && secret && !secret.from && <Text type="inherit"> (new {secret.kind})</Text>}
            </Text>
        );
    }

    return (
        <HStack gap={3} vAlign="center" wrap="wrap" xstyle={[styles.line, styles.changed]}>
            <Text type="code">~</Text>
            <VStack gap={0} xstyle={styles.grow}>
                <Text type="inherit">
                    <Text type="label">{name}</Text>
                    {changedIn &&
                        ` · value changed in version ${changedIn.number}${changedIn.created_by ? ` by ${changedIn.created_by}` : ''}`}
                </Text>
                {secret.kind === 'variable' && (
                    <Text type="code">
                        {secret.from?.value ?? '—'} → {secret.to?.value ?? '—'}
                    </Text>
                )}
            </VStack>
            {secret.kind === 'secret' && (
                <HStack gap={2} vAlign="center" wrap="wrap">
                    {secret.from && (
                        <RevealValue
                            versionId={secret.from.version_id}
                            label={`Reveal value at version ${from.number}`}
                        />
                    )}
                    {secret.to && (
                        <RevealValue
                            versionId={secret.to.version_id}
                            label={to.is_current ? 'Reveal current value' : `Reveal value at version ${to.number}`}
                        />
                    )}
                </HStack>
            )}
            <Link onClick={() => onShowValues(secret.id)} type="supporting">
                All earlier values
            </Link>
        </HStack>
    );
}

function RevealValue({ versionId, label }: { versionId: string; label: string }) {
    const shown = useReveal(
        async () => (await send<{ value: string }>('post', `/secret-versions/${versionId}/reveals`)).value,
    );

    if (shown.value !== null) {
        return (
            <HStack gap={2} vAlign="center">
                <Text type="code" wordBreak="break-all">
                    {shown.value}
                </Text>
                <Button label="Hide" variant="secondary" size="sm" onClick={shown.hide} />
            </HStack>
        );
    }

    return (
        <Button
            label={shown.blockedFor > 0 ? `Reveal in ${shown.blockedFor} s` : label}
            variant="secondary"
            size="sm"
            isLoading={shown.isRevealing}
            isDisabled={shown.blockedFor > 0}
            onClick={() => void shown.toggle()}
        />
    );
}

/** The secrets as they were at one end of the comparison, each with the value it held then. */
function SecretsAt({
    title,
    description,
    side,
    secrets,
    onShowValues,
}: {
    title: string;
    description: string;
    side: 'from' | 'to';
    secrets: Secret[];
    onShowValues: (id: string) => void;
}) {
    const present = secrets.filter((secret) => secret[side] !== null);

    if (present.length === 0) {
        return null;
    }

    return (
        <VStack gap={2}>
            <VStack gap={1}>
                <Heading level={5} accessibilityLevel={2}>
                    {title}
                </Heading>
                <Text type="supporting">{description}</Text>
            </VStack>
            <Card padding={0} width="100%">
                <List hasDividers>
                    {present.map((secret) => (
                        <SecretAt
                            key={secret.id}
                            secret={secret}
                            held={secret[side] as Held}
                            onShowValues={onShowValues}
                        />
                    ))}
                </List>
            </Card>
        </VStack>
    );
}

function SecretAt({ secret, held, onShowValues }: { secret: Secret; held: Held; onShowValues: (id: string) => void }) {
    const shown = useReveal(
        async () => (await send<{ value: string }>('post', `/secret-versions/${held.version_id}/reveals`)).value,
    );
    const isVariable = secret.kind === 'variable';
    const value = held.value ?? shown.value;
    const note = isVariable
        ? secret.replaced_in === null
            ? 'variable, unchanged'
            : `variable, replaced in version ${secret.replaced_in}`
        : `value from ${formatDate(held.set_at)}${secret.replaced_in === null ? ', still current' : `, replaced in version ${secret.replaced_in}`}`;

    return (
        <ListItem
            startContent={<Icon icon={isVariable ? VariableIcon : LockClosedIcon} size="sm" color="secondary" />}
            label={
                <Text>
                    <Text type="label">{secret.label}</Text>
                    <Text type="supporting"> · {secret.is_deleted ? `${note}, since deleted` : note}</Text>
                </Text>
            }
            endContent={
                <HStack gap={2} vAlign="center">
                    <Text type="code" color={value === null ? 'secondary' : undefined} wordBreak="break-all">
                        {value ?? '••••••••••••••••'}
                    </Text>
                    {!isVariable && (
                        <Button
                            label={
                                shown.value !== null
                                    ? 'Hide'
                                    : shown.blockedFor > 0
                                      ? `Reveal in ${shown.blockedFor} s`
                                      : 'Reveal'
                            }
                            variant="secondary"
                            size="sm"
                            isLoading={shown.isRevealing}
                            isDisabled={shown.blockedFor > 0 && shown.value === null}
                            onClick={() => void shown.toggle()}
                        />
                    )}
                    {!isVariable && (
                        <Link onClick={() => onShowValues(secret.id)} type="supporting">
                            Earlier values
                        </Link>
                    )}
                </HStack>
            }
        />
    );
}

/** A save of the page drawn as it read then, each secret revealing the value it held. */
function AsItWas({
    selected,
    from,
    secrets,
    onShowValues,
}: {
    selected: Shown;
    from: Shown;
    secrets: Secret[];
    onShowValues: (id: string) => void;
}) {
    const side = selected.id === from.id ? 'from' : 'to';
    const context = useMemo<SecretsContextValue>(
        () => ({
            canUpdate: false,
            isTemplate: false,
            secrets: new Map(
                secrets.map((secret) => [
                    secret.id,
                    { id: secret.id, kind: secret.kind, label: secret.label, value: secret[side]?.value ?? null },
                ]),
            ),
            revealUrl: (id) => {
                const held = secrets.find((secret) => secret.id === id)?.[side];

                return held ? `/secret-versions/${held.version_id}/reveals` : null;
            },
            fill: () => {},
            removeBlock: () => {},
            edit: () => {},
            remove: () => {},
            showHistory: onShowValues,
        }),
        [secrets, side, onShowValues],
    );

    return (
        <VStack gap={4}>
            <VStack gap={1}>
                <Heading level={2}>{selected.title}</Heading>
                <Text type="supporting">
                    {selected.is_current ? 'The current version, saved ' : 'Saved '}
                    {dayLabel(selected.created_at).toLowerCase()} at {timeOf(selected.created_at)}
                    {selected.created_by && ` by ${selected.created_by}`}
                </Text>
            </VStack>
            <SecretsContext.Provider value={context}>
                {selected.body.trim() === '' ? (
                    <Text color="secondary">This version of the page was empty.</Text>
                ) : (
                    <Markdown key={selected.id} plugins={[secretPlugin]} contentWidth="100%">
                        {selected.body}
                    </Markdown>
                )}
            </SecretsContext.Provider>
        </VStack>
    );
}

/** How many unchanged lines stay in view around each change. */
const CONTEXT = 1;

/** The changed rows with a little of what surrounds them. Longer unchanged runs fold into one row. */
function fold(rows: Row[]): Row[] {
    const isChange = (row: Row) => row.kind !== 'folded' && row.change !== 'kept';
    const near = rows.map((_, index) => rows.slice(Math.max(0, index - CONTEXT), index + CONTEXT + 1).some(isChange));
    const folded: Row[] = [];

    rows.forEach((row, index) => {
        if (near[index]) {
            folded.push(row);
            return;
        }

        const last = folded.at(-1);

        if (last?.kind === 'folded') {
            last.count++;
        } else {
            folded.push({ kind: 'folded', count: 1 });
        }
    });

    return folded;
}
