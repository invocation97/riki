import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Button } from '@astryxdesign/core/Button';
import { HStack } from '@astryxdesign/core/HStack';
import { Token } from '@astryxdesign/core/Token';
import { useState } from 'react';

import type { SaveStatus } from './useDraft';

interface Props {
    status: SaveStatus;
    onSave: () => void;
    onDiscard: () => void;
    /** What the discard warning calls the saved copy, such as “version 14”. */
    savedName: string;
    /** What the save button says, such as “Save template”. */
    saveLabel?: string;
}

/**
 * Where the document stands, with the buttons to keep or drop the changes. A document with nothing to save
 * shows nothing here, so the header stays quiet while someone reads.
 */
export default function SaveControls({ status, onSave, onDiscard, savedName, saveLabel = 'Save' }: Props) {
    const [isDiscarding, setIsDiscarding] = useState(false);

    if (status.kind === 'saved') {
        return null;
    }

    return (
        <HStack gap={2} vAlign="center">
            {status.kind === 'conflict' ? (
                <Token label="Not saved" color="red" />
            ) : status.kind === 'failed' ? (
                <Token label="Not saved" color="red" description={status.message} />
            ) : (
                <Token label={status.kind === 'saving' ? 'Saving…' : 'Unsaved changes'} color="yellow" />
            )}
            {status.kind !== 'conflict' && (
                <>
                    <Button
                        label="Discard"
                        variant="ghost"
                        isDisabled={status.kind === 'saving'}
                        onClick={() => setIsDiscarding(true)}
                    />
                    <Button
                        label={saveLabel}
                        tooltip={`${saveLabel} (⌘S)`}
                        variant="primary"
                        isLoading={status.kind === 'saving'}
                        onClick={onSave}
                    />
                </>
            )}
            <AlertDialog
                isOpen={isDiscarding}
                onOpenChange={setIsDiscarding}
                title="Discard unsaved changes?"
                description={`Your edits since ${savedName} will be lost. The saved copy stays as it is.`}
                cancelLabel="Keep editing"
                actionLabel="Discard changes"
                onAction={() => {
                    setIsDiscarding(false);
                    onDiscard();
                }}
            />
        </HStack>
    );
}

/** Asks before leaving a document with unsaved changes. */
export function LeaveDialog({
    isOpen,
    name,
    onLeave,
    onStay,
}: {
    isOpen: boolean;
    name: string;
    onLeave: () => void;
    onStay: () => void;
}) {
    return (
        <AlertDialog
            isOpen={isOpen}
            onOpenChange={(open) => !open && onStay()}
            title="Leave without saving?"
            description={`Your changes to ${name} haven't been saved. If you leave now, they're lost.`}
            cancelLabel="Keep editing"
            actionLabel="Leave without saving"
            onAction={onLeave}
        />
    );
}
