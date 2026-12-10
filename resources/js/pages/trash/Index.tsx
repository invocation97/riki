import { Button } from '@astryxdesign/core/Button';
import { Table } from '@astryxdesign/core/Table';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { colorVars } from '@astryxdesign/core/theme/tokens.stylex';
import { TrashIcon } from '@heroicons/react/24/outline';
import { InfiniteScroll, router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useState } from 'react';

import EmptyPanel from '../../components/EmptyPanel';
import AppLayout, { PageHeading } from '../../layouts/AppLayout';
import { dayLabel, formatDate, timeOf } from '../../lib';

// Table rows must be type aliases: an interface has no index signature for Table to read cells through.
type TrashedPage = {
    id: string;
    title: string;
    folder: { id: string; name: string; path: string } | null;
    deleted_at: string;
    deleted_by: string | null;
    erased_at: string;
};

/** A page this close to being erased is called out. */
const SOON_DAYS = 3;

const styles = stylex.create({
    soon: {
        color: colorVars['--color-text-warning'],
    },
});

export default function Index({ pages, days }: { pages: { data: TrashedPage[] }; days: number }) {
    const [restoring, setRestoring] = useState<string | null>(null);

    const restore = (page: TrashedPage) =>
        router.post(
            `/pages/${page.id}/restores`,
            {},
            { onStart: () => setRestoring(page.id), onFinish: () => setRestoring(null) },
        );

    return (
        <AppLayout title="Trash">
            <PageHeading
                title="Trash"
                description={`Deleted pages stay here for ${days} days, then they’re erased automatically. Restoring puts a page back in its folder with all its versions and secrets.`}
            />
            {pages.data.length === 0 ? (
                <EmptyPanel
                    icon={TrashIcon}
                    title="The trash is empty"
                    description={`Pages you move to the trash show up here for ${days} days.`}
                />
            ) : (
                <InfiniteScroll data="pages">
                    <Table
                        data={pages.data}
                        idKey="id"
                        columns={[
                            {
                                key: 'title',
                                header: 'Page',
                                renderCell: (page) => (
                                    <VStack gap={0}>
                                        <Text type="label">{page.title}</Text>
                                        {page.folder && <Text type="supporting">Was in {page.folder.path}</Text>}
                                    </VStack>
                                ),
                            },
                            {
                                key: 'deleted_at',
                                header: 'Deleted',
                                renderCell: (page) => (
                                    <VStack gap={0}>
                                        <Text>{page.deleted_by ?? 'Someone since removed'}</Text>
                                        <Text type="supporting">
                                            {dayLabel(page.deleted_at) === 'Today'
                                                ? `Today, ${timeOf(page.deleted_at)}`
                                                : formatDate(page.deleted_at)}
                                        </Text>
                                    </VStack>
                                ),
                            },
                            {
                                key: 'erased_at',
                                header: 'Erased',
                                renderCell: (page) => {
                                    const left = Math.max(
                                        0,
                                        Math.ceil((new Date(page.erased_at).getTime() - Date.now()) / 86_400_000),
                                    );

                                    return (
                                        <VStack gap={0}>
                                            <Text
                                                type={left <= SOON_DAYS ? 'label' : 'body'}
                                                xstyle={left <= SOON_DAYS ? styles.soon : undefined}
                                            >
                                                {left === 0 ? 'Today' : `In ${left} ${left === 1 ? 'day' : 'days'}`}
                                            </Text>
                                            <Text type="supporting">{formatDate(page.erased_at)}</Text>
                                        </VStack>
                                    );
                                },
                            },
                            {
                                key: 'id',
                                header: '',
                                align: 'end',
                                renderCell: (page) => (
                                    <Button
                                        label="Restore"
                                        variant="secondary"
                                        size="sm"
                                        isLoading={restoring === page.id}
                                        isDisabled={restoring !== null && restoring !== page.id}
                                        onClick={() => restore(page)}
                                    />
                                ),
                            },
                        ]}
                    />
                </InfiniteScroll>
            )}
        </AppLayout>
    );
}
