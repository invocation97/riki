import { markdownToEditorStateJSON } from '@astryxdesign/richtext';
import {
    $createParagraphNode,
    $getRoot,
    $getSelection,
    $isElementNode,
    $isParagraphNode,
    $isRangeSelection,
    $parseSerializedNode,
    type LexicalNode,
    type SerializedLexicalNode,
} from 'lexical';

import { extensions } from './secretSyntax';

/** The editor nodes for a piece of Markdown, secrets included. */
export function $nodesFromMarkdown(markdown: string): LexicalNode[] {
    const state = JSON.parse(markdownToEditorStateJSON(markdown, { extensions })) as {
        root: { children: SerializedLexicalNode[] };
    };

    return state.root.children.map((child) => $parseSerializedNode(child));
}

/** The top-level block the caret is in, if the editor has a caret. */
export function $currentBlock(): LexicalNode | null {
    const selection = $getSelection();

    if (!$isRangeSelection(selection)) {
        return null;
    }

    const anchor = selection.anchor.getNode();

    return anchor.getKey() === 'root' ? $getRoot().getFirstChild() : anchor.getTopLevelElement();
}

/**
 * Puts top-level blocks after `block`, taking its place when it is an empty paragraph,
 * and leaves the caret on the line after them so writing carries on.
 */
export function $placeBlocks(nodes: LexicalNode[], block: LexicalNode | null): void {
    const last = nodes.at(-1);

    if (!last) {
        return;
    }

    if (block === null || !block.isAttached()) {
        $getRoot().append(...nodes);
    } else {
        let previous = block;

        for (const node of nodes) {
            previous.insertAfter(node);
            previous = node;
        }

        if ($isParagraphNode(block) && block.getTextContentSize() === 0) {
            block.remove();
        }
    }

    const next = last.getNextSibling();

    if ($isElementNode(next) && !next.isInline()) {
        next.selectStart();
    } else {
        const paragraph = $createParagraphNode();
        last.insertAfter(paragraph);
        paragraph.selectStart();
    }
}

/** Whether the page has nothing written in it yet. */
export function $isBlank(): boolean {
    const root = $getRoot();
    const first = root.getFirstChild();

    return (
        root.getChildrenSize() <= 1 && (first === null || ($isParagraphNode(first) && first.getTextContentSize() === 0))
    );
}
