import { Button } from '@astryxdesign/core/Button';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Link } from '@astryxdesign/core/Link';
import { Selector } from '@astryxdesign/core/Selector';
import { Tab, TabList } from '@astryxdesign/core/TabList';
import { Table, type TableColumn } from '@astryxdesign/core/Table';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { Tooltip } from '@astryxdesign/core/Tooltip';
import { VStack } from '@astryxdesign/core/VStack';
import { spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { ArrowDownTrayIcon } from '@heroicons/react/24/outline';
import { InfiniteScroll, router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useEffect, useRef, useState } from 'react';

import AppLayout, { PageHeading } from '../../layouts/AppLayout';
import { dayLabel, formatDateTime, timeOf } from '../../lib';

type Kind = 'reveals' | 'secrets' | 'pages' | 'access' | 'logins';
type Period = 'day' | 'week' | 'month' | 'quarter' | 'all';

// Table rows must be type aliases: an interface has no index signature for Table to read cells through.
type AuditEvent = {
    id: string;
    action: string;
    /** What happened, in words: “Revealed secret”. */
    what: string;
    actor: string | null;
    /** What it happened to: a secret's label, a page's title, a folder's name. */
    subject: string;
    /** Where the subject is now, while it still exists. */
    href: string | null;
    detail: string;
    ip: string | null;
    created_at: string;
};

interface Filters {
    kind: Kind | null;
    q: string;
    actor: number | null;
    period: Period;
}

interface Props {
    /** The newest page of events; “Load older events” appends the next. */
    events: { data: AuditEvent[] };
    /** How many events match the filters, beyond the ones listed. */
    total: number;
    filters: Filters;
    people: { id: number; name: string }[];
}

const KINDS: { value: Kind | 'all'; label: string }[] = [
    { value: 'all', label: 'All' },
    { value: 'reveals', label: 'Reveals' },
    { value: 'secrets', label: 'Secrets' },
    { value: 'pages', label: 'Pages' },
    { value: 'access', label: 'Access and team' },
    { value: 'logins', label: 'Logins' },
];

const PERIODS: { value: Period; label: string; phrase: string }[] = [
    { value: 'day', label: 'Last 24 hours', phrase: 'in the last 24 hours' },
    { value: 'week', label: 'Last 7 days', phrase: 'in the last 7 days' },
    { value: 'month', label: 'Last 30 days', phrase: 'in the last 30 days' },
    { value: 'quarter', label: 'Last 90 days', phrase: 'in the last 90 days' },
    { value: 'all', label: 'All time', phrase: 'in all' },
];

const styles = stylex.create({
    search: {
        flexGrow: 1,
        minWidth: `calc(${spacingVars['--spacing-12']} * 4)`,
    },
});

const COLUMNS: TableColumn<AuditEvent>[] = [
    {
        key: 'created_at',
        header: 'When',
        renderCell: (event) => (
            <Tooltip content={formatDateTime(event.created_at)}>
                <Text hasTabularNumbers>
                    {dayLabel(event.created_at)} {timeOf(event.created_at)}
                </Text>
            </Tooltip>
        ),
    },
    {
        key: 'actor',
        header: 'Who',
        renderCell: (event) => event.actor ?? <Text color="secondary">Removed user</Text>,
    },
    { key: 'what', header: 'Event', renderCell: (event) => <Text type="label">{event.what}</Text> },
    {
        key: 'subject',
        header: 'On',
        renderCell: (event) => (
            <VStack gap={0}>
                {event.subject === '' ? (
                    <Text color="secondary">—</Text>
                ) : event.href ? (
                    <Link href={event.href}>{event.subject}</Link>
                ) : (
                    <Text>{event.subject}</Text>
                )}
                {event.detail && <Text type="supporting">{event.detail}</Text>}
            </VStack>
        ),
    },
    {
        key: 'ip',
        header: 'From',
        renderCell: (event) => <Text type="supporting">{event.ip ?? 'Unknown'}</Text>,
    },
];

export default function Index({ events, total, filters, people }: Props) {
    const [q, setQ] = useState(filters.q);
    const isFirst = useRef(true);

    const visit = (changes: Partial<Filters>) => {
        const next = { ...filters, q, ...changes };
        const query: Record<string, string> = {};

        if (next.kind) query.kind = next.kind;
        if (next.q.trim()) query.q = next.q.trim();
        if (next.actor) query.actor = String(next.actor);
        if (next.period !== 'week') query.period = next.period;

        router.get('/audit-events', query, { preserveState: true, preserveScroll: true, replace: true });
    };
    const latestVisit = useRef(visit);
    latestVisit.current = visit;

    // Typing waits for a pause before asking again.
    useEffect(() => {
        if (isFirst.current) {
            isFirst.current = false;
            return;
        }

        const timer = setTimeout(() => latestVisit.current({ q }), 300);

        return () => clearTimeout(timer);
    }, [q]);

    const exportQuery = new URLSearchParams(
        Object.entries({
            kind: filters.kind ?? '',
            q: filters.q,
            actor: filters.actor ? String(filters.actor) : '',
            period: filters.period,
        }).filter(([, value]) => value !== ''),
    ).toString();
    const phrase = PERIODS.find((period) => period.value === filters.period)?.phrase ?? '';

    return (
        <AppLayout
            title="Audit log"
            actions={
                <Button
                    label="Export CSV"
                    icon={<Icon icon={ArrowDownTrayIcon} />}
                    variant="secondary"
                    tooltip="Download the events these filters select, the newest 50,000 at most"
                    href={`/audit-exports?${exportQuery}`}
                />
            }
        >
            <PageHeading
                title="Audit log"
                description="Every reveal, change, access update and login in the workspace, newest first."
            />
            <VStack gap={4}>
                <TabList
                    value={filters.kind ?? 'all'}
                    onChange={(kind) => visit({ kind: kind === 'all' ? null : (kind as Kind) })}
                >
                    {KINDS.map((kind) => (
                        <Tab key={kind.value} value={kind.value} label={kind.label} />
                    ))}
                </TabList>
                <HStack gap={2} vAlign="center" wrap="wrap">
                    <TextInput
                        label="Search"
                        isLabelHidden
                        placeholder="Page, secret or folder"
                        startIcon="search"
                        value={q}
                        onChange={setQ}
                        containerXstyle={styles.search}
                    />
                    <Selector
                        label="Person"
                        isLabelHidden
                        options={[
                            { value: 'anyone', label: 'Anyone' },
                            ...people.map((person) => ({ value: String(person.id), label: person.name })),
                        ]}
                        value={filters.actor ? String(filters.actor) : 'anyone'}
                        hasSearch={people.length > 8}
                        onChange={(actor) => visit({ actor: actor && actor !== 'anyone' ? Number(actor) : null })}
                    />
                    <Selector
                        label="Period"
                        isLabelHidden
                        options={PERIODS.map(({ value, label }) => ({ value, label }))}
                        value={filters.period}
                        onChange={(period) => period && visit({ period: period as Period })}
                    />
                    <Text type="supporting">
                        {events.data.length.toLocaleString('en')} of {total.toLocaleString('en')}{' '}
                        {total === 1 ? 'event' : 'events'} {phrase}
                    </Text>
                </HStack>
                <InfiniteScroll
                    data="events"
                    manual
                    preserveUrl
                    next={({ loading, fetch, hasMore }) =>
                        hasMore && (
                            <HStack>
                                <Button
                                    label="Load older events"
                                    variant="secondary"
                                    isLoading={loading}
                                    onClick={fetch}
                                />
                            </HStack>
                        )
                    }
                >
                    <Table
                        data={events.data}
                        columns={COLUMNS}
                        idKey="id"
                        verticalAlign="top"
                        emptyState={
                            <Text color="secondary">
                                Nothing matches. Try another person, a longer period, or fewer words.
                            </Text>
                        }
                    />
                </InfiniteScroll>
            </VStack>
        </AppLayout>
    );
}
