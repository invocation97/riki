import { VStack } from '@astryxdesign/core/VStack';
import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { canManage } from '../lib';
import FolderPicker, { TOP_LEVEL } from './FolderPicker';
import FormDialog from './FormDialog';
import TextField from './TextField';

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    /** Where the folder goes unless the user picks another place; none means the top level. */
    parentId?: string | null;
}

export default function NewFolderDialog({ isOpen, onOpenChange, parentId = null }: Props) {
    const { folders, auth } = usePage().props;
    const isAdmin = auth.user?.role === 'admin';
    const given = folders.find((folder) => folder.id === parentId && canManage(folder))?.id;
    const fallback = given ?? (isAdmin ? TOP_LEVEL : folders.find(canManage)?.id) ?? null;
    const [chosen, setChosen] = useState<string | null>(null);
    const target = chosen ?? fallback;

    return (
        <FormDialog
            isOpen={isOpen}
            onOpenChange={(open) => {
                setChosen(null);
                onOpenChange(open);
            }}
            title="New folder"
            action="/folders"
            submitLabel="Create folder"
            transform={(data) => ({ ...data, parent_id: target === TOP_LEVEL ? null : target })}
        >
            {(errors) => (
                <VStack gap={4}>
                    <TextField label="Name" name="name" hasAutoFocus error={errors.name} />
                    <FolderPicker
                        label="Inside"
                        description={
                            target === TOP_LEVEL
                                ? 'A top-level folder starts with no one but admins. Add people with Access after creating it.'
                                : 'Everyone who can open the folder above can open this one.'
                        }
                        folders={folders}
                        value={target}
                        onChange={setChosen}
                        canPick={canManage}
                        topLevel={{ canPick: isAdmin }}
                        error={errors.parent_id}
                    />
                </VStack>
            )}
        </FormDialog>
    );
}
