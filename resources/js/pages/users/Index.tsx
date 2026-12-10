import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { Code } from '@astryxdesign/core/Code';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { List, ListItem } from '@astryxdesign/core/List';
import { Selector } from '@astryxdesign/core/Selector';
import { Table, type TableColumn } from '@astryxdesign/core/Table';
import { Text } from '@astryxdesign/core/Text';
import { Timestamp } from '@astryxdesign/core/Timestamp';
import { VStack } from '@astryxdesign/core/VStack';
import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import FormDialog from '../../components/FormDialog';
import SelectField from '../../components/SelectField';
import TextField from '../../components/TextField';
import AppLayout, { PageHeading } from '../../layouts/AppLayout';
import { formatDate, ROLE_LABELS } from '../../lib';
import type { Role } from '../../types';

// Table rows must be type aliases: an interface has no index signature for Table to read cells through.
type Member = {
    id: number;
    name: string;
    email: string;
    role: Role;
    has_two_factor: boolean;
    /** How many folders were shared with them directly. */
    folders: number;
    last_active_at: string | null;
};

type Invitation = {
    id: number;
    email: string;
    role: Role;
    expires_at: string;
    is_expired: boolean;
    invited_by: string | null;
};

interface Props {
    users: Member[];
    invitations: Invitation[];
}

const ROLE_OPTIONS = [
    { value: 'member', label: 'Member', description: 'Opens only the folders shared with them' },
    { value: 'admin', label: 'Admin', description: 'Opens everything and manages the team' },
];

function memberColumns(me: number | undefined): TableColumn<Member>[] {
    return [
        {
            key: 'name',
            header: 'Member',
            renderCell: (member) => (
                <VStack gap={0}>
                    <Text>
                        <Text type="label">{member.name}</Text>
                        {member.id === me && <Text color="secondary"> (you)</Text>}
                    </Text>
                    <Text type="supporting">
                        {member.email}
                        {!member.has_two_factor && ' · two-factor not set up yet'}
                    </Text>
                </VStack>
            ),
        },
        {
            key: 'role',
            header: 'Role',
            renderCell: (member) =>
                // Nobody changes their own role, so an admin can't lock the team out by accident.
                member.id === me ? (
                    ROLE_LABELS[member.role]
                ) : (
                    <Selector
                        label={`Role of ${member.name}`}
                        isLabelHidden
                        size="sm"
                        variant="secondary"
                        options={ROLE_OPTIONS}
                        value={member.role}
                        onChange={(role) =>
                            role &&
                            role !== member.role &&
                            router.put(`/users/${member.id}`, { role }, { preserveScroll: true })
                        }
                    />
                ),
        },
        {
            key: 'folders',
            header: 'Folders',
            renderCell: (member) =>
                member.role === 'admin'
                    ? 'All'
                    : member.folders === 0
                      ? 'None yet'
                      : `${member.folders} ${member.folders === 1 ? 'folder' : 'folders'}`,
        },
        {
            key: 'last_active_at',
            header: 'Last active',
            renderCell: (member) =>
                member.last_active_at ? (
                    <Timestamp value={member.last_active_at} type="body" color="primary" />
                ) : (
                    'Never'
                ),
        },
    ];
}

function expiry(invitation: Invitation): string {
    if (invitation.is_expired) {
        return `link expired ${formatDate(invitation.expires_at)}`;
    }

    const days = Math.ceil((new Date(invitation.expires_at).getTime() - Date.now()) / 86_400_000);

    return days <= 0 ? 'link expires today' : days === 1 ? 'link expires tomorrow' : `link expires in ${days} days`;
}

function CopyLinkButton({ url }: { url: string }) {
    const [copied, setCopied] = useState(false);

    return (
        <Button
            label={copied ? 'Copied' : 'Copy link'}
            variant="secondary"
            size="sm"
            clickAction={async () => {
                await navigator.clipboard.writeText(url);
                setCopied(true);
            }}
        />
    );
}

export default function Index({ users, invitations }: Props) {
    const [isInviting, setIsInviting] = useState(false);
    const { invitation: sent } = usePage().flash;
    const { auth } = usePage().props;

    return (
        <AppLayout
            title="Team"
            actions={<Button label="Invite someone" variant="primary" onClick={() => setIsInviting(true)} />}
        >
            <PageHeading
                title="Team"
                description={`${users.length} ${users.length === 1 ? 'member' : 'members'}. Admins see every folder. Members see only the folders shared with them.`}
            />
            <VStack gap={8}>
                {sent && (
                    <Banner
                        status="success"
                        title={`Invitation sent to ${sent.email}`}
                        description="The email holds this link. It is shown only now, so copy it if you'd rather pass it on yourself."
                        collapsible={false}
                        endContent={<CopyLinkButton url={sent.url} />}
                    >
                        <Code>{sent.url}</Code>
                    </Banner>
                )}

                <Table data={users} columns={memberColumns(auth.user?.id)} idKey="id" />

                {invitations.length > 0 && (
                    <VStack gap={2}>
                        <Heading level={5} accessibilityLevel={2}>
                            Pending invitations
                        </Heading>
                        <List hasDividers edge="flush">
                            {invitations.map((invitation) => (
                                <ListItem
                                    key={invitation.id}
                                    label={
                                        <Text>
                                            <Text type="label">{invitation.email}</Text>
                                            <Text color="secondary"> · {ROLE_LABELS[invitation.role]}</Text>
                                        </Text>
                                    }
                                    endContent={
                                        <HStack gap={3} vAlign="center">
                                            <Text type="supporting">
                                                {[
                                                    invitation.invited_by && `Sent by ${invitation.invited_by}`,
                                                    expiry(invitation),
                                                ]
                                                    .filter(Boolean)
                                                    .join(' · ')}
                                            </Text>
                                            <Button
                                                label="Revoke"
                                                variant="secondary"
                                                size="sm"
                                                clickAction={() =>
                                                    new Promise<void>((resolve) =>
                                                        router.delete(`/invitations/${invitation.id}`, {
                                                            preserveScroll: true,
                                                            onFinish: () => resolve(),
                                                        }),
                                                    )
                                                }
                                            />
                                        </HStack>
                                    }
                                />
                            ))}
                        </List>
                    </VStack>
                )}
            </VStack>

            <FormDialog
                isOpen={isInviting}
                onOpenChange={setIsInviting}
                title="Invite someone"
                subtitle="They get an email with a link that works once and expires in 7 days."
                action="/invitations"
                submitLabel="Send invitation"
            >
                {(errors) => (
                    <VStack gap={4}>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="off"
                            hasAutoFocus
                            error={errors.email}
                        />
                        <SelectField
                            label="Role"
                            name="role"
                            defaultValue="member"
                            options={ROLE_OPTIONS}
                            error={errors.role}
                        />
                    </VStack>
                )}
            </FormDialog>
        </AppLayout>
    );
}
