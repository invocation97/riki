import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import { borderVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { markdownToEditorStateJSON, RichTextEditor, type RichTextEditorRef } from '@astryxdesign/richtext';
import * as stylex from '@stylexjs/stylex';
import {
    $createParagraphNode,
    $getNearestNodeFromDOMNode,
    $getNodeByKey,
    $getRoot,
    type LexicalEditor,
    type NodeKey,
} from 'lexical';
import { type RefObject, useCallback, useMemo, useState } from 'react';

import { send } from './api';
import { $currentBlock, $isBlank, $nodesFromMarkdown, $placeBlocks } from './blocks';
import MarkdownPastePlugin from './MarkdownPastePlugin';
import SecretDialog, { type SecretAnswer, type SecretRequest } from './SecretDialog';
import SecretHistoryDialog from './SecretHistoryDialog';
import { type SecretKind, SecretsContext, type SecretsContextValue, type ShownSecret } from './SecretsContext';
import { $createSecretNode, $nodesOfSecret, extensions, type SecretData } from './secretSyntax';
import SlashMenuPlugin from './SlashMenuPlugin';
import { type PageTemplate, TemplateDialog, TemplateSuggestions } from './TemplatePicker';

// A page is a document, not a form field: no frame or focus ring, and its text lines up with the title.
// The negative margin is Astryx's in-place editing recipe, moving the field's inset outside the column.
const styles = stylex.create({
    document: {
        marginInline: `calc(-1 * (${spacingVars['--spacing-2']} + ${borderVars['--border-width']}))`,
        borderColor: 'transparent',
        boxShadow: 'none',
        backgroundColor: 'transparent',
    },
});

/** Set while a page is being made with “Start from a template”, for the editor that opens next. */
let templateRequested = false;

export function requestTemplateOnNextPage(isRequested: boolean) {
    templateRequested = isRequested;
}

function takeTemplateRequest(): boolean {
    const isRequested = templateRequested;
    templateRequested = false;

    return isRequested;
}

/** Where a new secret goes: after a block, or in place of a template's placeholder. */
type Target = { kind: 'after' | 'replace'; key: NodeKey | null };

type SecretTask = (SecretRequest & { mode: 'create'; target: Target }) | (SecretRequest & { mode: 'edit'; id: string });

interface Props {
    /** The page being written, or null for a template, which holds secret placeholders instead of secrets. */
    pageId: string | null;
    body: string;
    canUpdate: boolean;
    secrets: ShownSecret[];
    templates: PageTemplate[];
    editorRef: RefObject<RichTextEditorRef | null>;
    onChange: (body: string) => void;
    /** A secret is stored the moment it's added, before the text that shows it is saved. */
    onSecretCreated?: (id: string) => void;
    onTemplateApplied?: () => void;
    /** How many values each secret has held, by id. */
    valueCounts?: Record<string, number>;
}

export default function PageEditor({
    pageId,
    body,
    canUpdate,
    secrets,
    templates,
    editorRef,
    onChange,
    onSecretCreated,
    onTemplateApplied,
    valueCounts = {},
}: Props) {
    const showToast = useToast();
    const [initialState] = useState(() => markdownToEditorStateJSON(body, { extensions }));
    const [stored, setStored] = useState(() => new Map(secrets.map((secret) => [secret.id, secret])));
    const [historyOf, setHistoryOf] = useState<string | null>(null);
    const [isBlank, setIsBlank] = useState(body.trim() === '');
    const [secretTask, setSecretTask] = useState<SecretTask | null>(null);
    // A page made with “Start from a template” opens with the templates to pick from.
    const [templateTarget, setTemplateTarget] = useState<NodeKey | null | undefined>(() =>
        pageId !== null && body === '' && canUpdate && templates.length > 0 && takeTemplateRequest() ? null : undefined,
    );
    const [deleting, setDeleting] = useState<string | null>(null);
    const [isDeleting, setIsDeleting] = useState(false);

    const isTemplate = pageId === null;

    const editor = (): LexicalEditor | undefined => editorRef.current?.getEditor();

    // Reading through the editor, not just its state, lets Lexical map the element back to its node.
    const blockAt = useCallback(
        (element: HTMLElement): NodeKey | null =>
            editorRef.current?.getEditor().read(() => $getNearestNodeFromDOMNode(element)?.getKey() ?? null) ?? null,
        [editorRef],
    );

    const keep = useCallback(
        (id: string, secret: ShownSecret | null) =>
            setStored((current) => {
                const next = new Map(current);

                if (secret === null) {
                    next.delete(id);
                } else {
                    next.set(id, secret);
                }

                return next;
            }),
        [],
    );

    const context = useMemo<SecretsContextValue>(
        () => ({
            canUpdate,
            isTemplate,
            secrets: stored,
            revealUrl: (id) => `/secrets/${id}/reveals`,
            fill: (element, placeholderLabel, kind) =>
                setSecretTask({
                    mode: 'create',
                    kind,
                    label: placeholderLabel,
                    isPlaceholder: isTemplate,
                    target: { kind: 'replace', key: blockAt(element) },
                }),
            removeBlock: (element) => {
                const key = blockAt(element);

                editorRef.current?.getEditor().update(() => {
                    if (key !== null) {
                        $getNodeByKey(key)?.remove();
                    }

                    if ($getRoot().getChildrenSize() === 0) {
                        $getRoot().append($createParagraphNode());
                    }
                });
            },
            edit: (id) => {
                const secret = stored.get(id);

                setSecretTask({
                    mode: 'edit',
                    id,
                    kind: secret?.kind ?? 'secret',
                    label: secret?.label ?? '',
                    value: secret?.kind === 'variable' ? (secret.value ?? '') : undefined,
                });
            },
            remove: setDeleting,
            showHistory: isTemplate ? undefined : setHistoryOf,
            valueCount: (id) => valueCounts[id],
            pageHistoryUrl: isTemplate ? undefined : (id) => `/pages/${pageId}/revisions?secret=${id}`,
        }),
        [canUpdate, isTemplate, blockAt, editorRef, stored, valueCounts, pageId],
    );

    const isOwnSecret = useCallback((id: string) => stored.has(id), [stored]);

    const saveSecret = async ({ kind, label, value }: SecretAnswer) => {
        if (secretTask === null) {
            return;
        }

        if (secretTask.mode === 'edit') {
            const secret = await send<ShownSecret>(
                'put',
                `/secrets/${secretTask.id}`,
                value === '' ? { kind, label } : { kind, label, value },
            );
            keep(secret.id, secret);
            setSecretTask(null);
            showToast({ body: `${kind === 'secret' ? 'Secret' : 'Variable'} saved.` });
            return;
        }

        const { target } = secretTask;
        let data: SecretData = { label, kind };

        if (pageId !== null) {
            const secret = await send<ShownSecret>('post', `/pages/${pageId}/secrets`, { kind, label, value });

            keep(secret.id, secret);
            onSecretCreated?.(secret.id);
            data = { id: secret.id };
        }

        setSecretTask(null);

        editor()?.update(() => {
            const block = target.key === null ? null : $getNodeByKey(target.key);

            $placeBlocks([$createSecretNode(data)], block ?? $getRoot().getLastChild());

            if (target.kind === 'replace') {
                block?.remove();
            }
        });
        editor()?.focus();
    };

    const deleteSecret = async () => {
        if (deleting === null) {
            return;
        }

        setIsDeleting(true);

        try {
            await send('delete', `/secrets/${deleting}`);
            keep(deleting, null);

            editor()?.update(() => {
                $nodesOfSecret(deleting).forEach((node) => node.remove());

                if ($getRoot().getChildrenSize() === 0) {
                    $getRoot().append($createParagraphNode());
                }
            });
            showToast({ body: 'Deleted. Its values stay in the page’s history.' });
            setDeleting(null);
        } catch (error) {
            showToast({ body: (error as Error).message, type: 'error' });
        } finally {
            setIsDeleting(false);
        }
    };

    const insertTemplate = (template: PageTemplate, key: NodeKey | null) => {
        const target = editor();

        target?.update(() => {
            const block = key === null ? ($currentBlock() ?? $getRoot().getLastChild()) : $getNodeByKey(key);

            $placeBlocks($nodesFromMarkdown(template.body), block);
        });
        setTemplateTarget(undefined);

        if (isBlank) {
            onTemplateApplied?.();
        } else {
            target?.focus();
        }
    };

    const openSecretDialog = useCallback(
        (key: NodeKey | null, kind: SecretKind) =>
            setSecretTask({
                mode: 'create',
                kind,
                label: '',
                isPlaceholder: isTemplate,
                target: { kind: 'after', key },
            }),
        [isTemplate],
    );

    return (
        <SecretsContext.Provider value={context}>
            <VStack gap={6}>
                <RichTextEditor
                    ref={editorRef}
                    label={isTemplate ? 'Template text' : 'Page text'}
                    isLabelHidden
                    defaultValue={initialState}
                    markdownExtensions={extensions}
                    isReadOnly={!canUpdate}
                    placeholder={
                        canUpdate
                            ? `Start writing, or type / to add a ${isTemplate ? 'placeholder' : 'secret, a variable'}, a checklist, a table…`
                            : undefined
                    }
                    minHeight="16rem"
                    size="lg"
                    xstyle={styles.document}
                    plugins={
                        canUpdate && (
                            <>
                                <SlashMenuPlugin
                                    onSecret={openSecretDialog}
                                    onTemplate={templates.length > 0 ? setTemplateTarget : undefined}
                                    isTemplate={isTemplate}
                                />
                                <MarkdownPastePlugin isOwnSecret={isOwnSecret} />
                            </>
                        )
                    }
                    onChange={(state) => {
                        setIsBlank(state.read($isBlank));

                        const markdown = editorRef.current?.getMarkdown();

                        if (markdown !== undefined) {
                            onChange(markdown);
                        }
                    }}
                />
                {canUpdate && isBlank && templates.length > 0 && (
                    <TemplateSuggestions
                        templates={templates}
                        onPick={(template) =>
                            insertTemplate(
                                template,
                                editor()
                                    ?.getEditorState()
                                    .read(() => $getRoot().getFirstChild()?.getKey() ?? null) ?? null,
                            )
                        }
                    />
                )}
            </VStack>
            <SecretDialog
                request={secretTask}
                onClose={() => {
                    setSecretTask(null);
                    editor()?.focus();
                }}
                onSave={saveSecret}
            />
            <TemplateDialog
                templates={templates}
                isOpen={templateTarget !== undefined}
                onClose={() => setTemplateTarget(undefined)}
                onPick={(template) => insertTemplate(template, templateTarget ?? null)}
            />
            <SecretHistoryDialog
                secret={historyOf === null ? null : (stored.get(historyOf) ?? null)}
                canUpdate={canUpdate}
                onClose={() => setHistoryOf(null)}
                onRestored={(secret) => keep(secret.id, secret)}
            />
            <AlertDialog
                isOpen={deleting !== null}
                onOpenChange={(open) => !open && setDeleting(null)}
                title={`Delete ${(deleting && stored.get(deleting)?.label) || 'this secret'}?`}
                description="It's taken off the page for everyone. Its values stay in the page's history, from where an earlier version of the page can bring it back."
                actionLabel="Delete secret"
                onAction={deleteSecret}
                isActionLoading={isDeleting}
            />
        </SecretsContext.Provider>
    );
}
