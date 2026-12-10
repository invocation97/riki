import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Text } from '@astryxdesign/core/Text';
import { Timestamp } from '@astryxdesign/core/Timestamp';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import type { RichTextEditorRef } from '@astryxdesign/richtext';
import {
    ClipboardDocumentIcon,
    ClockIcon,
    DocumentDuplicateIcon,
    FolderArrowDownIcon,
    LockClosedIcon,
    StarIcon,
    TrashIcon,
} from '@heroicons/react/24/outline';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import type { Command } from '../../commands';
import { send } from '../../components/editor/api';
import PageEditor from '../../components/editor/PageEditor';
import SaveControls, { LeaveDialog } from '../../components/editor/SaveControls';
import type { ShownSecret } from '../../components/editor/SecretsContext';
import type { PageTemplate } from '../../components/editor/TemplatePicker';
import TitleInput from '../../components/editor/TitleInput';
import { isStale, useDraft } from '../../components/editor/useDraft';
import FormDialog from '../../components/FormDialog';
import MoveDialog from '../../components/MoveDialog';
import TextField from '../../components/TextField';
import AppLayout from '../../layouts/AppLayout';
import type { FolderSummary } from '../../types';

interface Props {
    page: {
        id: string;
        title: string;
        body: string;
        revision: number;
        updated_at: string;
        updated_by: string | null;
    };
    folder: FolderSummary;
    ancestors: FolderSummary[];
    secrets: ShownSecret[];
    /** How many values each secret has held, by id. */
    value_counts: Record<string, number>;
    /** How many versions of the page are saved. */
    versions: number;
    star_id: number | null;
    can: { update: boolean; delete: boolean };
    templates: PageTemplate[];
}

export default function Show(props: Props) {
    const { page } = props;
    const [discards, setDiscards] = useState(0);
    const isOutdated = isStale(`/pages/${page.id}`, page.revision);

    // Coming back through the browser's history brings the props this page first had, so fetch what was saved since.
    useEffect(() => {
        if (isOutdated) {
            router.reload({ only: ['page', 'secrets', 'versions', 'value_counts'] });
        }
    }, [isOutdated]);

    // Each fresh copy of the page starts a fresh editor, which reads its text only once.
    return (
        <PageScreen
            key={`${page.id}:${page.revision}:${discards}`}
            {...props}
            onDiscard={() =>
                router.reload({
                    only: ['page', 'secrets', 'versions', 'value_counts'],
                    onSuccess: () => setDiscards((n) => n + 1),
                })
            }
        />
    );
}

function PageScreen({
    page,
    folder,
    ancestors,
    secrets,
    value_counts: valueCounts,
    versions,
    star_id: initialStar,
    can,
    templates,
    onDiscard,
}: Props & { onDiscard: () => void }) {
    const showToast = useToast();
    const { name: appName, auth } = usePage().props;
    const editorRef = useRef<RichTextEditorRef>(null);
    const titleRef = useRef<HTMLInputElement>(null);
    const [title, setTitle] = useState(page.title);
    const [starId, setStarId] = useState(initialStar);
    // A save goes over fetch rather than Inertia, so the props keep describing the copy this screen opened with.
    const [lastSave, setLastSave] = useState({ versions, at: page.updated_at, by: page.updated_by });
    const [isSavingTemplate, setIsSavingTemplate] = useState(false);
    const [isDeleting, setIsDeleting] = useState(false);
    const [isMoving, setIsMoving] = useState(false);
    /** Secrets added since the last save. They are stored already, so dropping the text must drop them too. */
    const newSecrets = useRef(new Set<string>());

    const forgetUnused = (savedBody: string) => {
        newSecrets.current.forEach((id) => {
            if (!savedBody.includes(id)) {
                void send('delete', `/secrets/${id}`).catch(() => {});
            }
        });
        newSecrets.current.clear();
    };

    const draft = useDraft(`/pages/${page.id}`, { title: page.title, body: page.body }, page.revision, {
        prepare: untitled,
        onSaved: (saved) => {
            forgetUnused(saved.body);
            setLastSave((last) => ({
                versions: last.versions + 1,
                at: new Date().toISOString(),
                by: auth.user?.name ?? null,
            }));
            document.title = `${untitled(saved).title} · ${appName}`;
            showToast({ body: 'Saved.', uniqueID: 'page-saved' });
        },
        onAbandon: (saved) => forgetUnused(saved.body),
    });

    // A page made a moment ago still has its placeholder title, so naming it comes first.
    useEffect(() => {
        if (can.update && page.title === 'Untitled' && page.body === '') {
            titleRef.current?.select();
        }
    }, [can.update, page.title, page.body]);

    const rename = (next: string) => {
        setTitle(next);
        draft.change({ title: next });
    };

    const copyMarkdown = async () => {
        await navigator.clipboard.writeText(draft.latest.current.body);
        showToast({ body: 'Copied the page as Markdown. Secrets stay as references, without their values.' });
    };

    const toggleStar = async () => {
        try {
            if (starId === null) {
                setStarId((await send<{ id: number }>('post', `/pages/${page.id}/stars`)).id);
                showToast({ body: 'Starred. It’s on Home now.', uniqueID: 'star' });
            } else {
                await send('delete', `/stars/${starId}`);
                setStarId(null);
                showToast({ body: 'Removed from starred.', uniqueID: 'star' });
            }
        } catch (error) {
            showToast({ body: (error as Error).message, type: 'error' });
        }
    };

    const commands: Command[] = [
        {
            id: 'history',
            label: 'History',
            icon: ClockIcon,
            shortcut: 'mod+shift+y',
            run: () => router.visit(`/pages/${page.id}/revisions`),
        },
        {
            id: 'copy-markdown',
            label: 'Copy as Markdown',
            icon: ClipboardDocumentIcon,
            shortcut: 'mod+shift+c',
            run: () => void copyMarkdown(),
        },
        {
            id: 'star',
            label: starId === null ? 'Star' : 'Unstar',
            icon: StarIcon,
            run: () => void toggleStar(),
        },
        ...(can.update
            ? [
                  {
                      id: 'save-template',
                      label: 'Save as template…',
                      icon: DocumentDuplicateIcon,
                      // A template is made from the saved page, so the changes are saved first.
                      run: () => void draft.save().then((saved) => saved && setIsSavingTemplate(true)),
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
        ...(can.delete
            ? [
                  {
                      id: 'trash',
                      label: 'Move to trash…',
                      icon: TrashIcon,
                      isDestructive: true,
                      run: () => setIsDeleting(true),
                  },
              ]
            : []),
    ];

    const hasSecrets = secrets.some((secret) => secret.kind === 'secret');

    return (
        <AppLayout
            title={title || 'Untitled'}
            trail={[...ancestors, folder]}
            currentFolderId={folder.id}
            currentPageTitle={title}
            commands={commands}
            actions={
                can.update && (
                    <SaveControls
                        status={draft.status}
                        savedName={`version ${lastSave.versions}`}
                        onSave={() => void draft.save()}
                        onDiscard={() => {
                            forgetUnused(draft.saved.current.body);
                            onDiscard();
                            showToast({ body: 'Changes discarded.' });
                        }}
                    />
                )
            }
        >
            <VStack gap={6}>
                {draft.status.kind === 'conflict' && (
                    <Banner
                        status="warning"
                        title={`${draft.status.updatedBy ?? 'Someone else'} saved this page while you were editing.`}
                        description="Your latest changes were not saved. Copy them before loading the newer version."
                        collapsible={false}
                        endContent={
                            <HStack gap={2}>
                                <Button label="Copy my text" variant="secondary" size="sm" onClick={copyMarkdown} />
                                <Button
                                    label="Load their version"
                                    size="sm"
                                    onClick={() => router.reload({ only: ['page', 'secrets'] })}
                                />
                            </HStack>
                        }
                    />
                )}
                <VStack gap={3}>
                    {can.update ? (
                        <TitleInput
                            ref={titleRef}
                            label="Page title"
                            placeholder="Untitled"
                            value={title}
                            onChange={rename}
                            onEnter={() => editorRef.current?.focus()}
                        />
                    ) : (
                        <Heading level={1}>{title}</Heading>
                    )}
                    <HStack gap={3} hAlign="between" vAlign="center" wrap="wrap">
                        <Button
                            label={`${lastSave.versions} versions, open history`}
                            variant="secondary"
                            size="sm"
                            icon={<Icon icon={ClockIcon} />}
                            href={`/pages/${page.id}/revisions`}
                            tooltip="History (⌘⇧Y)"
                        >
                            <HStack gap={1} vAlign="center">
                                <Text type="label">
                                    {lastSave.versions} {lastSave.versions === 1 ? 'version' : 'versions'}
                                </Text>
                                <Text type="supporting">· updated</Text>
                                <Timestamp value={lastSave.at} hasTooltip={false} />
                                {lastSave.by && <Text type="supporting">by {lastSave.by}</Text>}
                            </HStack>
                        </Button>
                        {hasSecrets && (
                            <HStack gap={1} vAlign="center">
                                <Icon icon={LockClosedIcon} size="sm" color="secondary" />
                                <Text type="supporting">Reveals are logged</Text>
                            </HStack>
                        )}
                    </HStack>
                </VStack>
                <PageEditor
                    pageId={page.id}
                    body={page.body}
                    canUpdate={can.update}
                    secrets={secrets}
                    valueCounts={valueCounts}
                    templates={templates}
                    editorRef={editorRef}
                    onChange={(body) => draft.change({ body })}
                    onSecretCreated={(id) => newSecrets.current.add(id)}
                    onTemplateApplied={() => {
                        if (title.trim() === '' || title === 'Untitled') {
                            titleRef.current?.select();
                        }
                    }}
                />
            </VStack>
            <LeaveDialog
                isOpen={draft.leaving !== null}
                name={title || 'this page'}
                onLeave={draft.leave}
                onStay={draft.stay}
            />
            <MoveDialog
                key={folder.id}
                isOpen={isMoving}
                onOpenChange={setIsMoving}
                subject={{ kind: 'page', id: page.id, name: title || 'Untitled', folderId: folder.id }}
            />
            <FormDialog
                isOpen={isSavingTemplate}
                onOpenChange={setIsSavingTemplate}
                title="Save as template"
                subtitle="Anyone can start a page from it. Secrets become empty placeholders, so no values are copied."
                action={`/pages/${page.id}/templates`}
                errorBag="template"
                submitLabel="Save template"
            >
                {(errors) => (
                    <VStack gap={4}>
                        <TextField
                            name="name"
                            label="Name"
                            defaultValue={title === 'Untitled' ? '' : title}
                            error={errors.name}
                            hasAutoFocus
                        />
                        <TextField
                            name="description"
                            label="Description"
                            description="When should someone use it?"
                            isOptional
                            error={errors.description}
                        />
                    </VStack>
                )}
            </FormDialog>
            <AlertDialog
                isOpen={isDeleting}
                onOpenChange={setIsDeleting}
                title={`Move ${title || 'this page'} to the trash?`}
                description={`It stays in the trash for 30 days, then it’s erased for good. Editors can restore it until then.${
                    secrets.length > 0
                        ? ` Its ${secrets.length} ${secrets.length === 1 ? 'secret goes' : 'secrets go'} with it.`
                        : ''
                }`}
                actionLabel="Move to trash"
                onAction={() => router.delete(`/pages/${page.id}`)}
            />
        </AppLayout>
    );
}

function untitled(draft: { title: string; body: string }) {
    return { ...draft, title: draft.title.trim() || 'Untitled' };
}
