import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Avatar } from '@astryxdesign/core/Avatar';
import { AvatarGroup } from '@astryxdesign/core/AvatarGroup';
import { Button } from '@astryxdesign/core/Button';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Layout, LayoutContent } from '@astryxdesign/core/Layout';
import { List, ListItem } from '@astryxdesign/core/List';
import { Spinner } from '@astryxdesign/core/Spinner';
import { Text } from '@astryxdesign/core/Text';
import { Timestamp } from '@astryxdesign/core/Timestamp';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import { spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import {
    DocumentTextIcon,
    FolderArrowDownIcon,
    FolderIcon,
    FolderPlusIcon,
    PencilSquareIcon,
    PlusIcon,
    TrashIcon,
    UsersIcon,
} from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useEffect, useState } from 'react';

import { type Command, useShell } from '../../commands';
import AccessDialog, { type Access } from '../../components/AccessDialog';
import { send } from '../../components/editor/api';
import EmptyPanel from '../../components/EmptyPanel';
import FormDialog from '../../components/FormDialog';
import MoveDialog from '../../components/MoveDialog';
import TextField from '../../components/TextField';
import AppLayout, { PageHeading } from '../../layouts/AppLayout';
import type { AccessLevel, FolderSummary } from '../../types';

interface Props {
    folder: FolderSummary & { parent_id: string | null };
    ancestors: FolderSummary[];
    /** The folders inside, each with how many pages it holds, its own folders' included. */
    children: (FolderSummary & { pages: number })[];
    pages: { id: string; title: string; secrets: number; updated_at: string; updated_by: string | null }[];
    can: {
        create_folder: boolean;
        create_page: boolean;
        manage_access: boolean;
        update: boolean;
        delete: boolean;
        /** May delete folders like this one, though this one still holds something. */
        see_delete: boolean;
    };
    access: Access | null;
    /** Who can open the folder: how many, the first few names, and what the user may do here. */
    audience: { count: number; people: string[]; level: AccessLevel | null; is_admin: boolean };
}

const styles = stylex.create({
    count: {
        minWidth: `calc(${spacingVars['--spacing-12']} * 2)`,
    },
});

const YOUR_ACCESS: Record<AccessLevel, string> = {
    reader: 'you can read',
    editor: 'you can edit',
    manager: 'you manage access',
};

export default function Show({ folder, ancestors, children, pages, can, access, audience }: Props) {
    const shell = useShell();
    const showToast = useToast();
    const [isMoving, setIsMoving] = useState(false);
    const [isManagingAccess, setIsManagingAccess] = useState(false);
    const [isShowingAudience, setIsShowingAudience] = useState(false);
    const [isRenaming, setIsRenaming] = useState(false);
    const [isDeleting, setIsDeleting] = useState(false);

    const deleteFolder = () =>
        router.delete(`/folders/${folder.id}`, {
            onError: (errors) => {
                setIsDeleting(false);
                showToast({ body: errors.name ?? 'This folder could not be deleted.', type: 'error' });
            },
        });

    const commands: Command[] = [
        ...(access ? [{ id: 'access', label: 'Access…', icon: UsersIcon, run: () => setIsManagingAccess(true) }] : []),
        ...(can.create_folder
            ? [
                  {
                      id: 'subfolder',
                      label: 'New subfolder…',
                      icon: FolderPlusIcon,
                      run: () => shell.newFolder(folder.id),
                  },
              ]
            : []),
        ...(can.update
            ? [
                  {
                      id: 'rename',
                      label: 'Rename…',
                      icon: PencilSquareIcon,
                      shortcut: 'f2',
                      run: () => setIsRenaming(true),
                  },
                  {
                      id: 'move',
                      label: 'Move…',
                      icon: FolderArrowDownIcon,
                      shortcut: 'mod+shift+m',
                      run: () => setIsMoving(true),
                  },
              ]
            : []),
        ...(can.see_delete
            ? [
                  {
                      id: 'delete',
                      label: 'Delete folder…',
                      icon: TrashIcon,
                      isDestructive: true,
                      isDisabled: !can.delete,
                      description: can.delete ? undefined : 'Move or delete what’s inside first.',
                      run: () => setIsDeleting(true),
                  },
              ]
            : []),
    ];

    const isEmpty = children.length === 0 && pages.length === 0;
    const contents = [
        children.length > 0 && `${children.length} ${children.length === 1 ? 'folder' : 'folders'}`,
        pages.length > 0 && `${pages.length} ${pages.length === 1 ? 'page' : 'pages'}`,
    ].filter(Boolean);

    return (
        <AppLayout
            title={folder.name}
            trail={ancestors}
            currentFolderId={folder.id}
            commands={commands}
            actions={
                <>
                    <AudienceChip
                        audience={audience}
                        onClick={() => (access ? setIsManagingAccess(true) : setIsShowingAudience(true))}
                    />
                    {can.create_page && (
                        <Button
                            label="New page"
                            variant="primary"
                            icon={<Icon icon={PlusIcon} />}
                            tooltip="New page (⌘⌥N)"
                            onClick={() => shell.newPage(folder.id)}
                        />
                    )}
                </>
            }
        >
            <PageHeading
                title={folder.name}
                description={contents.length > 0 ? contents.join(' and ') : 'No pages yet'}
            />
            {isEmpty ? (
                <EmptyPanel
                    icon={FolderIcon}
                    title="This folder is empty"
                    description={
                        can.create_page
                            ? can.create_folder
                                ? 'Add a page to start writing, or a folder to organise what comes next.'
                                : 'Add a page to start writing.'
                            : 'Nothing here yet. Pages that editors add will show up here.'
                    }
                    actions={
                        (can.create_page || can.create_folder) && (
                            <HStack gap={2}>
                                {can.create_page && (
                                    <Button
                                        label="New page"
                                        icon={<Icon icon={PlusIcon} />}
                                        onClick={() => shell.newPage(folder.id)}
                                    />
                                )}
                                {can.create_folder && (
                                    <Button
                                        label="New subfolder"
                                        variant="ghost"
                                        icon={<Icon icon={FolderPlusIcon} />}
                                        onClick={() => shell.newFolder(folder.id)}
                                    />
                                )}
                            </HStack>
                        )
                    }
                />
            ) : (
                <VStack gap={6}>
                    {children.length > 0 && (
                        <List header={<Text type="label">Folders</Text>} hasDividers edge="flush">
                            {children.map((child) => (
                                <ListItem
                                    key={child.id}
                                    label={child.name}
                                    href={`/folders/${child.id}`}
                                    startContent={<Icon icon={FolderIcon} color="secondary" />}
                                    endContent={
                                        <Text type="supporting">
                                            {child.pages} {child.pages === 1 ? 'page' : 'pages'}
                                        </Text>
                                    }
                                />
                            ))}
                        </List>
                    )}
                    {pages.length > 0 && (
                        <List header={<Text type="label">Pages</Text>} hasDividers edge="flush">
                            {pages.map((page) => (
                                <ListItem
                                    key={page.id}
                                    label={page.title}
                                    href={`/pages/${page.id}`}
                                    startContent={<Icon icon={DocumentTextIcon} color="secondary" />}
                                    endContent={
                                        <HStack gap={6} vAlign="center">
                                            <Text type="supporting" xstyle={styles.count}>
                                                {page.secrets === 0
                                                    ? 'No secrets'
                                                    : `${page.secrets} ${page.secrets === 1 ? 'secret' : 'secrets'}`}
                                            </Text>
                                            <HStack gap={1} vAlign="center">
                                                {page.updated_by && <Text type="supporting">{page.updated_by} ·</Text>}
                                                <Timestamp value={page.updated_at} />
                                            </HStack>
                                        </HStack>
                                    }
                                />
                            ))}
                        </List>
                    )}
                </VStack>
            )}

            <MoveDialog
                key={folder.parent_id ?? 'top'}
                isOpen={isMoving}
                onOpenChange={setIsMoving}
                subject={{ kind: 'folder', id: folder.id, name: folder.name, parentId: folder.parent_id }}
            />
            <FormDialog
                isOpen={isRenaming}
                onOpenChange={setIsRenaming}
                title="Rename folder"
                action={`/folders/${folder.id}`}
                method="put"
                submitLabel="Rename"
            >
                {(errors) => (
                    <TextField label="Name" name="name" defaultValue={folder.name} hasAutoFocus error={errors.name} />
                )}
            </FormDialog>
            <AlertDialog
                isOpen={isDeleting}
                onOpenChange={setIsDeleting}
                title={`Delete the folder “${folder.name}”?`}
                description={[
                    'The folder is empty, so nothing else is deleted.',
                    `The ${audience.count} ${audience.count === 1 ? 'person' : 'people'} who could open it lose that access.`,
                    audience.is_admin
                        ? 'Pages from it still in the trash are erased for good.'
                        : 'While pages from it are still in the trash, only an admin can delete it.',
                    'This can’t be undone.',
                ].join(' ')}
                actionLabel="Delete folder"
                onAction={deleteFolder}
            />
            {access && (
                <AccessDialog
                    isOpen={isManagingAccess}
                    onOpenChange={setIsManagingAccess}
                    folder={folder}
                    access={access}
                />
            )}
            <AudienceDialog folder={folder} isOpen={isShowingAudience} onOpenChange={setIsShowingAudience} />
        </AppLayout>
    );
}

/** Who can open the folder, at a glance, and what the user may do in it. */
function AudienceChip({ audience, onClick }: { audience: Props['audience']; onClick: () => void }) {
    const yours = audience.is_admin ? 'you’re an admin' : audience.level ? YOUR_ACCESS[audience.level] : '';

    return (
        <Button
            label={`${audience.count} ${audience.count === 1 ? 'person' : 'people'} can open this folder`}
            variant="secondary"
            onClick={onClick}
        >
            <HStack gap={2} vAlign="center">
                <AvatarGroup size="xsm">
                    {audience.people.map((name) => (
                        <Avatar key={name} name={name} tooltip={false} />
                    ))}
                </AvatarGroup>
                <Text type="label">
                    {audience.count} {audience.count === 1 ? 'person' : 'people'}
                </Text>
                {yours && <Text type="supporting">· {yours}</Text>}
            </HStack>
        </Button>
    );
}

/** The people who can open the folder, for someone who can't change who they are. */
function AudienceDialog({
    folder,
    isOpen,
    onOpenChange,
}: {
    folder: FolderSummary;
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
}) {
    const [people, setPeople] = useState<{ id: number; name: string }[] | null>(null);

    useEffect(() => {
        if (isOpen && people === null) {
            send<{ people: { id: number; name: string }[] }>('get', `/folders/${folder.id}/audience`)
                .then((answer) => setPeople(answer.people))
                .catch(() => setPeople([]));
        }
    }, [isOpen, people, folder.id]);

    return (
        <Dialog isOpen={isOpen} onOpenChange={onOpenChange} width={440}>
            <Layout
                height="auto"
                header={
                    <DialogHeader
                        title={`Who can open ${folder.name}`}
                        subtitle="Admins, and everyone given access here or to a folder above. A folder’s managers decide who’s on this list."
                        onOpenChange={onOpenChange}
                    />
                }
                content={
                    <LayoutContent>
                        {people === null ? (
                            <HStack hAlign="center">
                                <Spinner />
                            </HStack>
                        ) : (
                            <List density="compact">
                                {people.map((person) => (
                                    <ListItem
                                        key={person.id}
                                        label={person.name}
                                        startContent={<Avatar name={person.name} size="sm" tooltip={false} />}
                                    />
                                ))}
                            </List>
                        )}
                    </LayoutContent>
                }
            />
        </Dialog>
    );
}
