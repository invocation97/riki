import { Card } from '@astryxdesign/core/Card';
import { Divider } from '@astryxdesign/core/Divider';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Kbd } from '@astryxdesign/core/Kbd';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import {
    Bars3BottomLeftIcon,
    ChatBubbleBottomCenterTextIcon,
    CheckCircleIcon,
    CodeBracketIcon,
    DocumentDuplicateIcon,
    H1Icon,
    H2Icon,
    H3Icon,
    ListBulletIcon,
    LockClosedIcon,
    MinusIcon,
    NumberedListIcon,
    TableCellsIcon,
    VariableIcon,
} from '@heroicons/react/24/outline';
import { $createCodeNode, $isCodeNode } from '@lexical/code';
import { INSERT_HORIZONTAL_RULE_COMMAND } from '@lexical/extension';
import { $insertList } from '@lexical/list';
import { useLexicalComposerContext } from '@lexical/react/LexicalComposerContext';
import {
    LexicalTypeaheadMenuPlugin,
    MenuOption,
    useBasicTypeaheadTriggerMatch,
} from '@lexical/react/LexicalTypeaheadMenuPlugin';
import { $createHeadingNode, $createQuoteNode } from '@lexical/rich-text';
import { $setBlocksType } from '@lexical/selection';
import { INSERT_TABLE_COMMAND } from '@lexical/table';
import * as stylex from '@stylexjs/stylex';
import { $createParagraphNode, $getSelection, $isRangeSelection, type LexicalEditor, type NodeKey } from 'lexical';
import {
    type ComponentType,
    type RefObject,
    type SVGProps,
    useCallback,
    useEffect,
    useMemo,
    useRef,
    useState,
} from 'react';
import { createPortal } from 'react-dom';

import { $currentBlock } from './blocks';
import type { SecretKind } from './SecretsContext';

type HeroIcon = ComponentType<SVGProps<SVGSVGElement>>;

type Group = 'Insert' | 'Text and blocks';

class Command extends MenuOption {
    constructor(
        readonly group: Group,
        readonly label: string,
        /** A few words at the end of the row, such as “Masked, logged”. */
        readonly hint: string,
        readonly glyph: HeroIcon,
        readonly keywords: string[],
        /** Runs inside an editor update, once the typed `/query` is gone. */
        readonly run: (editor: LexicalEditor) => void,
    ) {
        super(label);
    }

    matches(query: string): boolean {
        const words = [this.label, ...this.keywords].map((word) => word.toLowerCase());

        return words.some((word) => word.includes(query.toLowerCase()));
    }
}

/**
 * Opens a dialog once the editor has finished removing the typed command. Opened sooner, the editor
 * puts its caret back afterwards and takes the focus away from the dialog's first field.
 */
function afterUpdate(open: (key: NodeKey | null) => void, key: NodeKey | null) {
    setTimeout(() => open(key));
}

const styles = stylex.create({
    menu: {
        maxHeight: 'min(26rem, 50vh)',
    },
    footer: {
        paddingInline: spacingVars['--spacing-2'],
        paddingBlock: spacingVars['--spacing-1'],
    },
});

interface Props {
    /** Opens the secret dialog to add a secret or variable where the block `key` is. */
    onSecret: (key: NodeKey | null, kind: SecretKind) => void;
    /** Opens the template picker to insert a template where the block `key` is. Leave out to offer no templates. */
    onTemplate?: (key: NodeKey | null) => void;
    /** A template holds placeholders that ask for a value later, not stored secrets. */
    isTemplate?: boolean;
}

export default function SlashMenuPlugin({ onSecret, onTemplate, isTemplate = false }: Props) {
    const [editor] = useLexicalComposerContext();
    const [query, setQuery] = useState<string | null>(null);
    const menu = useRef<HTMLElement>(null);
    const slash = useBasicTypeaheadTriggerMatch('/', { minLength: 0 });

    const commands = useMemo(() => {
        const blockKey = () => $currentBlock()?.getKey() ?? null;
        const setBlock = (create: Parameters<typeof $setBlocksType>[1]) => $setBlocksType($getSelection(), create);

        return [
            new Command(
                'Insert',
                'Secret',
                isTemplate ? 'Placeholder, masked' : 'Masked, logged',
                LockClosedIcon,
                ['password', 'key', 'token', 'credential', 'login', 'placeholder'],
                () => afterUpdate((key) => onSecret(key, 'secret'), blockKey()),
            ),
            new Command(
                'Insert',
                'Variable',
                isTemplate ? 'Placeholder, plain' : 'Plain, copyable',
                VariableIcon,
                ['url', 'user', 'username', 'email', 'host', 'field', 'placeholder'],
                () => afterUpdate((key) => onSecret(key, 'variable'), blockKey()),
            ),
            ...(onTemplate
                ? [
                      new Command(
                          'Insert',
                          'Template',
                          'Insert one',
                          DocumentDuplicateIcon,
                          ['starter', 'snippet'],
                          () => afterUpdate(onTemplate, blockKey()),
                      ),
                  ]
                : []),
            new Command('Text and blocks', 'Heading 1', '#', H1Icon, ['title', 'h1'], () =>
                setBlock(() => $createHeadingNode('h1')),
            ),
            new Command('Text and blocks', 'Heading 2', '##', H2Icon, ['subtitle', 'h2'], () =>
                setBlock(() => $createHeadingNode('h2')),
            ),
            new Command('Text and blocks', 'Heading 3', '###', H3Icon, ['h3'], () =>
                setBlock(() => $createHeadingNode('h3')),
            ),
            new Command('Text and blocks', 'Checklist', '[ ]', CheckCircleIcon, ['todo', 'task', 'checkbox'], () =>
                $insertList('check'),
            ),
            new Command('Text and blocks', 'Bulleted list', '-', ListBulletIcon, ['unordered', 'ul'], () =>
                $insertList('bullet'),
            ),
            new Command('Text and blocks', 'Numbered list', '1.', NumberedListIcon, ['ordered', 'ol', 'steps'], () =>
                $insertList('number'),
            ),
            new Command('Text and blocks', 'Code block', '```', CodeBracketIcon, ['snippet', 'shell', 'pre'], () =>
                setBlock(() => $createCodeNode()),
            ),
            new Command('Text and blocks', 'Table', '3 × 3', TableCellsIcon, ['grid'], (target) =>
                target.dispatchCommand(INSERT_TABLE_COMMAND, { rows: '3', columns: '3', includeHeaders: true }),
            ),
            new Command(
                'Text and blocks',
                'Quote',
                'Callout',
                ChatBubbleBottomCenterTextIcon,
                ['blockquote', 'callout', 'note'],
                () => setBlock(() => $createQuoteNode()),
            ),
            new Command('Text and blocks', 'Divider', '---', MinusIcon, ['rule', 'hr', 'separator'], (target) =>
                target.dispatchCommand(INSERT_HORIZONTAL_RULE_COMMAND, undefined),
            ),
            new Command('Text and blocks', 'Text', 'Paragraph', Bars3BottomLeftIcon, ['paragraph', 'body'], () =>
                setBlock(() => $createParagraphNode()),
            ),
        ];
    }, [onSecret, onTemplate, isTemplate]);

    const options = useMemo(
        () => (query === null ? commands : commands.filter((command) => command.matches(query))),
        [commands, query],
    );

    // Typing a slash inside a code block is code, not a command.
    const trigger = useCallback(
        (text: string, target: LexicalEditor) => {
            const selection = $getSelection();

            if ($isRangeSelection(selection) && $isCodeNode(selection.anchor.getNode().getTopLevelElement())) {
                return null;
            }

            return slash(text, target);
        },
        [slash],
    );

    const select = useCallback(
        (command: Command, typed: { remove: () => void } | null, close: () => void) => {
            editor.update(() => {
                typed?.remove();
                command.run(editor);
            });
            close();
        },
        [editor],
    );

    return (
        <LexicalTypeaheadMenuPlugin<Command>
            onQueryChange={setQuery}
            onSelectOption={select}
            triggerFn={trigger}
            options={options}
            menuRenderFn={(anchor, { selectedIndex, selectOptionAndCleanUp }) =>
                anchor.current && options.length > 0
                    ? createPortal(
                          <SlashMenu
                              menu={menu}
                              options={options}
                              selectedIndex={selectedIndex}
                              onSelect={selectOptionAndCleanUp}
                          />,
                          anchor.current,
                      )
                    : null
            }
        />
    );
}

function SlashMenu({
    menu,
    options,
    selectedIndex,
    onSelect,
}: {
    menu: RefObject<HTMLElement | null>;
    options: Command[];
    selectedIndex: number | null;
    onSelect: (option: Command) => void;
}) {
    // Keeps the highlighted command in view as the arrow keys move through a long list.
    useEffect(() => {
        menu.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' });
    }, [menu, selectedIndex]);

    const groups = (['Insert', 'Text and blocks'] as const)
        .map((group) => ({ group, options: options.filter((option) => option.group === group) }))
        .filter(({ options: inGroup }) => inGroup.length > 0);

    return (
        <Card elevation="high" padding={1} width={320}>
            <VStack gap={1}>
                <VStack ref={menu} isScrollable gap={2} xstyle={styles.menu}>
                    {groups.map(({ group, options: inGroup }) => (
                        <List
                            key={group}
                            density="compact"
                            header={
                                <Text type="label" color="secondary">
                                    {group}
                                </Text>
                            }
                        >
                            {inGroup.map((option) => (
                                <ListItem
                                    key={option.key}
                                    label={option.label}
                                    startContent={<Icon icon={option.glyph} size="sm" color="secondary" />}
                                    endContent={<Text type="supporting">{option.hint}</Text>}
                                    isSelected={options.indexOf(option) === selectedIndex}
                                    onClick={() => onSelect(option)}
                                />
                            ))}
                        </List>
                    ))}
                </VStack>
                <Divider />
                <HStack gap={3} vAlign="center" xstyle={styles.footer}>
                    <HStack gap={1} vAlign="center">
                        <Kbd keys="up" />
                        <Kbd keys="down" />
                        <Text type="supporting">move</Text>
                    </HStack>
                    <HStack gap={1} vAlign="center">
                        <Kbd keys="enter" />
                        <Text type="supporting">insert</Text>
                    </HStack>
                    <HStack gap={1} vAlign="center">
                        <Kbd keys="escape" />
                        <Text type="supporting">close</Text>
                    </HStack>
                </HStack>
            </VStack>
        </Card>
    );
}
