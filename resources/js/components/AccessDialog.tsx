import { Button } from '@astryxdesign/core/Button';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Layout, LayoutContent, LayoutFooter } from '@astryxdesign/core/Layout';
import { List, ListItem } from '@astryxdesign/core/List';
import { Selector } from '@astryxdesign/core/Selector';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { XMarkIcon } from '@heroicons/react/24/outline';
import { router, useForm } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';

import { ACCESS_LABELS, ACCESS_OPTIONS } from '../lib';
import type { AccessLevel, FolderSummary, Person } from '../types';

const styles = stylex.create({
    grow: {
        flexGrow: 1,
        minWidth: 0,
    },
    // The person picker takes the row's spare room, never the space these need for their labels.
    keep: {
        flexShrink: 0,
    },
});

interface Grant {
    id: number;
    level: AccessLevel;
    user: Person;
}

export interface Access {
    grants: Grant[];
    inherited: (Grant & { from: string })[];
    candidates: Person[];
}

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    folder: FolderSummary;
    access: Access;
}

export default function AccessDialog({ isOpen, onOpenChange, folder, access }: Props) {
    const grantsUrl = `/folders/${folder.id}/grants`;
    const form = useForm<{ user_id: string | null; level: AccessLevel }>({ user_id: null, level: 'reader' });

    const add = () => form.post(grantsUrl, { preserveScroll: true, onSuccess: () => form.reset() });

    // Granting again to someone who already has access here changes their level.
    const change = (grant: Grant, level: string | null) =>
        level && router.post(grantsUrl, { user_id: grant.user.id, level }, { preserveScroll: true });

    return (
        <Dialog isOpen={isOpen} onOpenChange={onOpenChange} purpose="form" width={560}>
            <Layout
                height="auto"
                header={
                    <DialogHeader
                        title={`Access to ${folder.name}`}
                        subtitle="Applies to everything inside this folder. Admins can open everything."
                        onOpenChange={onOpenChange}
                    />
                }
                content={
                    <LayoutContent>
                        <VStack gap={5}>
                            <HStack gap={2} vAlign="end">
                                <Selector
                                    label="Add someone"
                                    isLabelHidden
                                    width="100%"
                                    containerXstyle={styles.grow}
                                    placeholder="Add a person by name or email"
                                    emptyText="Everyone on the team already has access here"
                                    hasSearch={access.candidates.length > 8}
                                    options={access.candidates.map((person) => ({
                                        value: String(person.id),
                                        label: person.name,
                                        description: person.email,
                                    }))}
                                    value={form.data.user_id ?? undefined}
                                    onChange={(id) => form.setData('user_id', id)}
                                    status={
                                        form.errors.user_id
                                            ? { type: 'error', message: form.errors.user_id }
                                            : undefined
                                    }
                                />
                                <Selector
                                    label="Access level"
                                    isLabelHidden
                                    containerXstyle={styles.keep}
                                    options={ACCESS_OPTIONS}
                                    value={form.data.level}
                                    onChange={(level) => level && form.setData('level', level as AccessLevel)}
                                />
                                <Button
                                    label="Add"
                                    variant="secondary"
                                    xstyle={styles.keep}
                                    isDisabled={!form.data.user_id}
                                    isLoading={form.processing}
                                    onClick={add}
                                />
                            </HStack>

                            {access.grants.length > 0 && (
                                <List header={<Text type="label">Set on this folder</Text>} edge="flush">
                                    {access.grants.map((grant) => (
                                        <ListItem
                                            key={grant.id}
                                            label={grant.user.name}
                                            description={grant.user.email}
                                            endContent={
                                                <HStack gap={1} vAlign="center">
                                                    <Selector
                                                        label={`Access level for ${grant.user.name}`}
                                                        isLabelHidden
                                                        variant="ghost"
                                                        size="sm"
                                                        options={ACCESS_OPTIONS}
                                                        value={grant.level}
                                                        onChange={(level) => change(grant, level)}
                                                    />
                                                    <Button
                                                        label={`Remove ${grant.user.name}`}
                                                        tooltip="Remove access"
                                                        variant="ghost"
                                                        size="sm"
                                                        isIconOnly
                                                        icon={<Icon icon={XMarkIcon} />}
                                                        onClick={() =>
                                                            router.delete(`/grants/${grant.id}`, {
                                                                preserveScroll: true,
                                                            })
                                                        }
                                                    />
                                                </HStack>
                                            }
                                        />
                                    ))}
                                </List>
                            )}

                            {[...new Set(access.inherited.map((grant) => grant.from))].map((from) => (
                                <List key={from} header={<Text type="label">Inherited from {from}</Text>} edge="flush">
                                    {access.inherited
                                        .filter((grant) => grant.from === from)
                                        .map((grant) => (
                                            <ListItem
                                                key={grant.id}
                                                label={grant.user.name}
                                                description={grant.user.email}
                                                endContent={<Text type="supporting">{ACCESS_LABELS[grant.level]}</Text>}
                                            />
                                        ))}
                                </List>
                            ))}

                            {access.grants.length === 0 && access.inherited.length === 0 && (
                                <Text color="secondary">Only admins can open this folder so far.</Text>
                            )}
                        </VStack>
                    </LayoutContent>
                }
                footer={
                    <LayoutFooter>
                        <HStack gap={4} hAlign="between" vAlign="center">
                            <Text type="supporting">
                                {access.inherited.length > 0
                                    ? 'Change inherited access on the folder it comes from. '
                                    : ''}
                                Every change is logged.
                            </Text>
                            <Button label="Done" variant="primary" onClick={() => onOpenChange(false)} />
                        </HStack>
                    </LayoutFooter>
                }
            />
        </Dialog>
    );
}
