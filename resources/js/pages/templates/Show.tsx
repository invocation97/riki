import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import type { RichTextEditorRef } from '@astryxdesign/richtext';
import { ClipboardDocumentIcon, TrashIcon } from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import PageEditor from '../../components/editor/PageEditor';
import SaveControls, { LeaveDialog } from '../../components/editor/SaveControls';
import TitleInput from '../../components/editor/TitleInput';
import { isStale, useDraft } from '../../components/editor/useDraft';
import type { Command } from '../../commands';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    template: {
        id: string;
        name: string;
        description: string | null;
        body: string;
        revision: number;
        updated_at: string;
        created_by: string | null;
    };
    can: { update: boolean; delete: boolean };
}

const TRAIL = [{ id: 'templates', name: 'Templates', href: '/templates' }];

export default function Show(props: Props) {
    const { template } = props;
    const [discards, setDiscards] = useState(0);
    const isOutdated = isStale(`/templates/${template.id}`, template.revision);

    useEffect(() => {
        if (isOutdated) {
            router.reload({ only: ['template'] });
        }
    }, [isOutdated]);

    return (
        <TemplateScreen
            key={`${template.id}:${template.revision}:${discards}`}
            {...props}
            onDiscard={() => router.reload({ only: ['template'], onSuccess: () => setDiscards((n) => n + 1) })}
        />
    );
}

function TemplateScreen({ template, can, onDiscard }: Props & { onDiscard: () => void }) {
    const showToast = useToast();
    const editorRef = useRef<RichTextEditorRef>(null);
    const descriptionRef = useRef<HTMLInputElement>(null);
    const [name, setName] = useState(template.name);
    const [description, setDescription] = useState(template.description ?? '');
    const [isDeleting, setIsDeleting] = useState(false);
    const draft = useDraft(
        `/templates/${template.id}`,
        { name: template.name, description: template.description ?? '', body: template.body },
        template.revision,
        // An emptied name keeps the saved one, since every template needs a name of its own.
        { prepare: (changes) => ({ ...changes, name: changes.name.trim() || template.name }) },
    );

    const copyMarkdown = async () => {
        await navigator.clipboard.writeText(draft.latest.current.body);
        showToast({ body: 'Copied the template as Markdown.' });
    };

    const commands: Command[] = [
        {
            id: 'copy-markdown',
            label: 'Copy as Markdown',
            icon: ClipboardDocumentIcon,
            shortcut: 'mod+shift+c',
            run: () => void copyMarkdown(),
        },
        ...(can.delete
            ? [
                  {
                      id: 'delete',
                      label: 'Delete template…',
                      icon: TrashIcon,
                      isDestructive: true,
                      run: () => setIsDeleting(true),
                  },
              ]
            : []),
    ];

    return (
        <AppLayout
            title={name.trim() || template.name}
            trail={TRAIL}
            commands={commands}
            actions={
                can.update && (
                    <SaveControls
                        status={draft.status}
                        savedName="the last save"
                        saveLabel="Save template"
                        onSave={() => void draft.save()}
                        onDiscard={onDiscard}
                    />
                )
            }
        >
            <VStack gap={6}>
                {draft.status.kind === 'conflict' && (
                    <Banner
                        status="warning"
                        title="Someone else saved this template while you were editing."
                        description="Your latest changes were not saved. Copy them before loading the newer version."
                        collapsible={false}
                        endContent={
                            <Button
                                label="Load their version"
                                size="sm"
                                onClick={() => router.reload({ only: ['template'] })}
                            />
                        }
                    />
                )}
                <VStack gap={1}>
                    {can.update ? (
                        <>
                            <TitleInput
                                label="Template name"
                                placeholder="Name the template"
                                value={name}
                                onChange={(next) => {
                                    setName(next);
                                    draft.change({ name: next });
                                }}
                                onEnter={() => descriptionRef.current?.focus()}
                            />
                            <TitleInput
                                ref={descriptionRef}
                                variant="subtitle"
                                label="Description"
                                placeholder="When should someone use it?"
                                value={description}
                                onChange={(next) => {
                                    setDescription(next);
                                    draft.change({ description: next });
                                }}
                                onEnter={() => editorRef.current?.focus()}
                            />
                        </>
                    ) : (
                        <>
                            <Heading level={1}>{template.name}</Heading>
                            {template.description && <Text color="secondary">{template.description}</Text>}
                        </>
                    )}
                    <Text type="supporting">
                        {template.created_by ? `Template by ${template.created_by} · ` : ''}
                        Placeholders ask for a value when someone creates a page from this template.
                    </Text>
                </VStack>
                <PageEditor
                    pageId={null}
                    body={template.body}
                    canUpdate={can.update}
                    secrets={[]}
                    templates={[]}
                    editorRef={editorRef}
                    onChange={(body) => draft.change({ body })}
                />
            </VStack>
            <LeaveDialog
                isOpen={draft.leaving !== null}
                name={name.trim() || template.name}
                onLeave={draft.leave}
                onStay={draft.stay}
            />
            <AlertDialog
                isOpen={isDeleting}
                onOpenChange={setIsDeleting}
                title={`Delete ${template.name}?`}
                description="Pages already started from it keep their text."
                actionLabel="Delete template"
                onAction={() => router.delete(`/templates/${template.id}`)}
            />
        </AppLayout>
    );
}
