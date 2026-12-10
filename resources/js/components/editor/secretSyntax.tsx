import { createMarkdownPlugin, type MarkdownPluginData } from '@astryxdesign/core/Markdown/plugins';
import { createRichTextExtension } from '@astryxdesign/richtext';
import { $dfs } from '@lexical/utils';
import { $parseSerializedNode, type LexicalNode, type SerializedLexicalNode } from 'lexical';

import SecretBlock from './SecretBlock';
import type { SecretKind } from './SecretsContext';

/** A stored secret or variable, or a template's placeholder for one that is waiting for a value. */
export type SecretData = { id: string } | { label: string; kind: SecretKind };

const PLUGIN = 'riki-secret';

// Mirrors the server's reading of page text: a secret sits alone on its line. A stored one is
// always written `{{secret <id>}}`, whatever its kind; a placeholder names its kind.
const LINE =
    /^\{\{(?:secret ([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})|(secret|variable) "([^"\n]{1,200})")\}\}[ \t]*(?=\n|$)/;

export const secretPlugin = createMarkdownPlugin({
    name: PLUGIN,
    apiVersion: 1,
    parseKey: `${PLUGIN}/1`,
    syntax: {
        block: [
            {
                startsWith: ['{{secret ', '{{variable '],
                maxSpan: 260,
                tokenize(input) {
                    const match = LINE.exec(input.source.slice(input.offset, input.end));

                    if (!match) {
                        return { status: 'no-match' };
                    }

                    const data: SecretData = match[1]
                        ? { id: match[1] }
                        : { label: match[3], kind: match[2] as SecretKind };

                    return {
                        status: 'match',
                        end: input.offset + match[0].length,
                        node: { type: 'extension', plugin: PLUGIN, name: 'secret', display: 'block', data },
                    };
                },
            },
        ],
    },
    renderers: {
        secret: {
            render: ({ node }) => <SecretBlock data={node.data as SecretData} />,
            toText: (node) => {
                const data = node.data as SecretData;

                return 'label' in data ? data.label : 'Secret';
            },
        },
    },
});

/** What the editor needs to read and draw secrets. Pass the same list everywhere Markdown is converted. */
export const extensions = [createRichTextExtension(secretPlugin)];

export function secretSource(data: SecretData): string {
    return 'id' in data ? `{{secret ${data.id}}}` : `{{${data.kind} "${data.label.replaceAll('"', "'")}"}}`;
}

export function $createSecretNode(data: SecretData): LexicalNode {
    return $parseSerializedNode({
        type: 'astryx-markdown-extension',
        version: 1,
        plugin: PLUGIN,
        apiVersion: 1,
        name: 'secret',
        display: 'block',
        data: data as MarkdownPluginData,
        source: secretSource(data),
        format: 0,
    } as SerializedLexicalNode);
}

/** The secret a node stands for, or null when it is something else. */
export function $secretOf(node: LexicalNode): SecretData | null {
    if (node.getType() !== 'astryx-markdown-extension') {
        return null;
    }

    const facts = (node as LexicalNode & { getFacts(): { plugin: string; data: unknown } }).getFacts();

    return facts.plugin === PLUGIN ? (facts.data as SecretData) : null;
}

/** Every block in the page that shows the stored secret `id`. */
export function $nodesOfSecret(id: string): LexicalNode[] {
    return $dfs()
        .map(({ node }) => node)
        .filter((node) => {
            const secret = $secretOf(node);

            return secret !== null && 'id' in secret && secret.id === id;
        });
}
