import { $isCodeNode } from '@lexical/code';
import { useLexicalComposerContext } from '@lexical/react/LexicalComposerContext';
import { $isTableCellNode } from '@lexical/table';
import { $findMatchingParent } from '@lexical/utils';
import {
    $addUpdateTag,
    $getSelection,
    $isParagraphNode,
    $isRangeSelection,
    $isSelectionCapturedInDecoratorInput,
    COMMAND_PRIORITY_LOW,
    isDOMNode,
    PASTE_COMMAND,
    PASTE_TAG,
} from 'lexical';
import { useEffect } from 'react';

import { $nodesFromMarkdown } from './blocks';

// Markdown that starts a block: a heading, a list item, a quote, a fence, a table row or a rule.
const BLOCK = /^ {0,3}(?:#{1,6}\s|[-*+]\s|\d{1,9}[.)]\s|>|```|~~~|\|.*\|[ \t]*$|(?:[-*_][ \t]*){3,}$)/m;

// Markdown inside a line: strong or struck-through text, code, or a link.
const INLINE = /\*\*\S(?:.*?\S)?\*\*|__\S(?:.*?\S)?__|~~\S(?:.*?\S)?~~|`[^`\n]+`|\[[^\]\n]+\]\([^)\s]+\)/;

// A web page or another rich editor puts its structure on the clipboard as HTML, which pastes better
// than its text. Code editors such as VS Code only put styled spans there, around Markdown source.
const STRUCTURE = /<(?:h[1-6]|p|ul|ol|li|table|blockquote|pre|code|strong|b|em|i|a)[\s>]/i;

const STORED_SECRET = /\{\{secret ([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\}\}/g;

export function looksLikeMarkdown(text: string): boolean {
    return BLOCK.test(text) || INLINE.test(text);
}

/**
 * The page's own secrets stay as they are. A secret from another page, as "Copy as Markdown" writes
 * it, becomes a blank to fill in here, as a template's placeholder does.
 */
export function withForeignSecretsAsBlanks(markdown: string, isOwnSecret: (id: string) => boolean): string {
    return markdown.replace(STORED_SECRET, (reference, id: string) =>
        isOwnSecret(id) ? reference : '{{secret "Secret"}}',
    );
}

function hasRichStructure(data: DataTransfer): boolean {
    return data.types.includes('application/x-lexical-editor') || STRUCTURE.test(data.getData('text/html'));
}

interface Props {
    isOwnSecret: (id: string) => boolean;
}

/** Turns Markdown pasted as plain text into headings, lists, code, tables and secrets. */
export default function MarkdownPastePlugin({ isOwnSecret }: Props) {
    const [editor] = useLexicalComposerContext();

    useEffect(
        () =>
            editor.registerCommand(
                PASTE_COMMAND,
                (event) => {
                    if (isDOMNode(event.target) && $isSelectionCapturedInDecoratorInput(event.target)) {
                        return false;
                    }

                    const data = 'clipboardData' in event ? event.clipboardData : null;
                    const text = data?.getData('text/plain') ?? '';
                    const selection = $getSelection();

                    if (data === null || hasRichStructure(data) || !looksLikeMarkdown(text)) {
                        return false;
                    }

                    if (!$isRangeSelection(selection)) {
                        return false;
                    }

                    const start = (selection.isBackward() ? selection.focus : selection.anchor).getNode();

                    if ($findMatchingParent(start, $isCodeNode) !== null) {
                        return false;
                    }

                    const nodes = $nodesFromMarkdown(withForeignSecretsAsBlanks(text, isOwnSecret));
                    const first = nodes[0];
                    const isInline = nodes.length === 1 && $isParagraphNode(first);

                    // A table cell holds a line of text, not a run of blocks.
                    if (!isInline && $findMatchingParent(start, $isTableCellNode) !== null) {
                        return false;
                    }

                    event.preventDefault();
                    $addUpdateTag(PASTE_TAG);
                    selection.insertNodes(isInline ? first.getChildren() : nodes);

                    return true;
                },
                COMMAND_PRIORITY_LOW,
            ),
        [editor, isOwnSecret],
    );

    return null;
}
