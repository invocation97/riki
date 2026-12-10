import { Banner } from '@astryxdesign/core/Banner';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { canAddPages, canManage } from '../lib';
import type { FolderNode } from '../types';
import { names, useAudience } from './audience';
import FolderPicker, { TOP_LEVEL } from './FolderPicker';
import FormDialog from './FormDialog';

/** What is being moved, and where it is now. */
export type MoveSubject =
    | { kind: 'page'; id: string; name: string; folderId: string }
    | { kind: 'folder'; id: string; name: string; parentId: string | null };

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    subject: MoveSubject;
}

export default function MoveDialog({ isOpen, onOpenChange, subject }: Props) {
    const { folders, auth } = usePage().props;
    const isAdmin = auth.user?.role === 'admin';
    const current = subject.kind === 'page' ? subject.folderId : (subject.parentId ?? TOP_LEVEL);
    const [target, setTarget] = useState(current);
    const [filter, setFilter] = useState('');
    const byId = new Map(folders.map((folder) => [folder.id, folder]));

    // A folder can't go inside itself, nor anywhere below itself.
    const insideSubject = (folder: FolderNode): boolean => {
        for (let at: FolderNode | undefined = folder; at; at = at.parent_id ? byId.get(at.parent_id) : undefined) {
            if (at.id === subject.id) {
                return true;
            }
        }

        return false;
    };

    const canPick = (folder: FolderNode) =>
        subject.kind === 'page' ? canAddPages(folder) : canManage(folder) && !insideSubject(folder);

    const pathOf = (id: string) => {
        const steps: string[] = [];

        for (let at = byId.get(id); at; at = at.parent_id ? byId.get(at.parent_id) : undefined) {
            steps.unshift(at.name);
        }

        return steps.join(' / ');
    };

    // A page is seen by whoever can open its folder. A folder keeps its own grants, so only the page case is
    // simple enough to spell out.
    const before = useAudience(isOpen && subject.kind === 'page' ? current : null);
    const after = useAudience(isOpen && subject.kind === 'page' && target !== current ? target : null);
    const losing = before && after ? before.filter((person) => !after.some((each) => each.id === person.id)) : [];
    const gaining = before && after ? after.filter((person) => !before.some((each) => each.id === person.id)) : [];
    const targetName = target === TOP_LEVEL ? 'the top level' : (byId.get(target)?.name ?? 'here');

    return (
        <FormDialog
            isOpen={isOpen}
            onOpenChange={(open) => {
                setTarget(current);
                setFilter('');
                onOpenChange(open);
            }}
            title={`Move “${subject.name}”`}
            subtitle={current === TOP_LEVEL ? 'Currently at the top level' : `Currently in ${pathOf(current)}`}
            action={`/${subject.kind === 'page' ? 'pages' : 'folders'}/${subject.id}/moves`}
            submitLabel={target === current ? 'Move here' : `Move to ${targetName}`}
            transform={() =>
                subject.kind === 'page' ? { folder_id: target } : { parent_id: target === TOP_LEVEL ? null : target }
            }
        >
            {(errors) => (
                <VStack gap={3}>
                    <TextInput
                        label="Filter folders"
                        isLabelHidden
                        placeholder="Filter folders"
                        startIcon="search"
                        value={filter}
                        onChange={setFilter}
                    />
                    <FolderPicker
                        label="Move to"
                        folders={folders}
                        value={target}
                        onChange={setTarget}
                        canPick={canPick}
                        currentId={current}
                        filter={filter}
                        topLevel={subject.kind === 'folder' ? { canPick: isAdmin } : null}
                        error={errors.folder_id ?? errors.parent_id}
                    />
                    {(losing.length > 0 || gaining.length > 0) && after && before && (
                        <Banner
                            status="warning"
                            title={`Access changes: ${targetName} is shared with ${after.length} ${after.length === 1 ? 'person' : 'people'} instead of ${before.length}.`}
                            description={[
                                losing.length > 0 && `${names(losing)} will lose access.`,
                                gaining.length > 0 && `${names(gaining)} will be able to read it.`,
                            ]
                                .filter(Boolean)
                                .join(' ')}
                            collapsible={false}
                        />
                    )}
                    {subject.kind === 'folder' && (
                        <Banner
                            status="info"
                            title="Access set on the folder moves with it."
                            description="Access it had from the folders above comes from its new place instead."
                            collapsible={false}
                        />
                    )}
                </VStack>
            )}
        </FormDialog>
    );
}
