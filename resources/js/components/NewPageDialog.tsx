import { CheckboxInput } from '@astryxdesign/core/CheckboxInput';
import { VStack } from '@astryxdesign/core/VStack';
import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { canAddPages } from '../lib';
import { useAudience } from './audience';
import { requestTemplateOnNextPage } from './editor/PageEditor';
import FolderPicker from './FolderPicker';
import FormDialog from './FormDialog';
import TextField from './TextField';

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    /** Where the page goes unless the user picks another folder. */
    folderId?: string;
}

export default function NewPageDialog({ isOpen, onOpenChange, folderId }: Props) {
    const { folders } = usePage().props;
    const fallback =
        folders.find((folder) => folder.id === folderId && canAddPages(folder)) ?? folders.find(canAddPages);
    const [chosen, setChosen] = useState<string | null>(null);
    const [fromTemplate, setFromTemplate] = useState(false);
    const target = chosen ?? fallback?.id ?? null;
    const audience = useAudience(isOpen ? target : null);

    return (
        <FormDialog
            isOpen={isOpen}
            onOpenChange={(open) => {
                setChosen(null);
                setFromTemplate(false);
                onOpenChange(open);
            }}
            title="New page"
            action={`/folders/${target}/pages`}
            submitLabel="Create page"
            transform={(data) => {
                requestTemplateOnNextPage(fromTemplate);

                return data as Record<string, string>;
            }}
        >
            {(errors) => (
                <VStack gap={4}>
                    <TextField
                        label="Title"
                        name="title"
                        placeholder="Untitled"
                        isOptional
                        hasAutoFocus
                        error={errors.title}
                    />
                    <FolderPicker
                        label="Folder"
                        description={`Only folders where you can edit are listed.${
                            audience
                                ? ` ${audience.length} ${audience.length === 1 ? 'person' : 'people'} will see this page.`
                                : ''
                        }`}
                        folders={folders}
                        value={target}
                        onChange={setChosen}
                        canPick={canAddPages}
                    />
                    <CheckboxInput label="Start from a template" value={fromTemplate} onChange={setFromTemplate} />
                </VStack>
            )}
        </FormDialog>
    );
}
