import { CommandPalette, CommandPaletteFooter, CommandPaletteInput } from '@astryxdesign/core/CommandPalette';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon, type IconType } from '@astryxdesign/core/Icon';
import { Kbd } from '@astryxdesign/core/Kbd';
import { Text } from '@astryxdesign/core/Text';
import type { SearchableItem, SearchSource } from '@astryxdesign/core/Typeahead';
import { DocumentTextIcon, FolderIcon } from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useMemo, useRef } from 'react';

import type { Command } from '../commands';
import { send } from './editor/api';
import Shortcut from './Shortcut';

type Group = 'On this page' | 'Pages and folders' | 'Create' | 'Go to';

type Item = SearchableItem<{
    group: Group;
    icon: IconType;
    description?: string;
    shortcut?: string;
    run: () => void;
}>;

interface Found {
    pages: { id: string; title: string; path: string | null }[];
    folders: { id: string; name: string; path: string }[];
}

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    /** What the current screen offers. */
    commands: Command[];
    create: Command[];
    goTo: Command[];
}

const styles = stylex.create({
    label: {
        flexGrow: 1,
        minWidth: 0,
    },
});

/**
 * ⌘K: search page and folder titles, and run anything the current screen, the create menu or the
 * navigation offers. Starting with `>` leaves only the commands.
 */
export default function CommandMenu({ isOpen, onOpenChange, commands, create, goTo }: Props) {
    /** What each listed row does, so picking one can run it. */
    const runs = useRef(new Map<string, () => void>());

    const source = useMemo<SearchSource<Item>>(() => {
        const remember = (items: Item[]) => {
            items.forEach((item) => runs.current.set(item.id, item.auxiliaryData?.run ?? (() => {})));

            return items;
        };
        const asItems = (list: Command[], group: Group): Item[] =>
            list
                .filter((command) => !command.isDisabled)
                .map((command) => ({
                    id: `command:${group}:${command.id}`,
                    label: command.label,
                    auxiliaryData: {
                        group,
                        icon: command.icon ?? DocumentTextIcon,
                        shortcut: command.shortcut,
                        run: command.run,
                    },
                }));
        const everyCommand = [
            ...asItems(commands, 'On this page'),
            ...asItems(create, 'Create'),
            ...asItems(goTo, 'Go to'),
        ];
        const matching = (query: string) => {
            const words = query.toLowerCase().split(/\s+/).filter(Boolean);

            return everyCommand.filter((item) => words.every((word) => item.label.toLowerCase().includes(word)));
        };
        const found = async (query: string): Promise<Item[]> => {
            const answer = await send<Found>('get', `/search?q=${encodeURIComponent(query)}`);

            return [
                ...answer.pages.map((page) => ({
                    id: `page:${page.id}`,
                    label: page.title,
                    auxiliaryData: {
                        group: 'Pages and folders' as const,
                        icon: DocumentTextIcon,
                        description: page.path ?? undefined,
                        run: () => router.visit(`/pages/${page.id}`),
                    },
                })),
                ...answer.folders.map((folder) => ({
                    id: `folder:${folder.id}`,
                    label: folder.name,
                    auxiliaryData: {
                        group: 'Pages and folders' as const,
                        icon: FolderIcon,
                        description: folder.path || undefined,
                        run: () => router.visit(`/folders/${folder.id}`),
                    },
                })),
            ];
        };

        return {
            async bootstrap() {
                const recent = await found('').catch(() => []);
                const onThisPage = everyCommand.filter((item) => item.auxiliaryData?.group === 'On this page');

                return remember([
                    ...onThisPage,
                    ...recent,
                    ...everyCommand.filter((item) => !onThisPage.includes(item)),
                ]);
            },
            async search(query, context) {
                const trimmed = query.trim();

                if (trimmed.startsWith('>')) {
                    return remember(matching(trimmed.slice(1)));
                }

                const local = remember(matching(trimmed));
                context?.update(local);
                const pages = await found(trimmed).catch(() => []);
                const here = local.filter((item) => item.auxiliaryData?.group === 'On this page');

                return remember([...here, ...pages, ...local.filter((item) => !here.includes(item))]);
            },
        };
    }, [commands, create, goTo]);

    return (
        <CommandPalette
            isOpen={isOpen}
            onOpenChange={onOpenChange}
            searchSource={source}
            label="Search and commands"
            input={
                <CommandPaletteInput
                    label="Search pages, or type > for commands"
                    placeholder="Search pages, or type > for commands"
                />
            }
            emptySearchText="Nothing matches. Searches cover page and folder names and secret labels, never values."
            onValueChange={(id) => {
                // The palette closes itself first, so a command that opens a dialog gets the focus.
                const run = runs.current.get(id);
                setTimeout(() => run?.(), 0);
            }}
            renderItem={(item) => (
                <HStack gap={3} vAlign="center" width="100%">
                    <Icon icon={item.auxiliaryData?.icon ?? DocumentTextIcon} color="secondary" size="sm" />
                    <HStack gap={2} vAlign="center" xstyle={styles.label}>
                        <Text>{item.label}</Text>
                        {item.auxiliaryData?.description && (
                            <Text type="supporting" maxLines={1}>
                                {item.auxiliaryData.description}
                            </Text>
                        )}
                    </HStack>
                    {item.auxiliaryData?.shortcut && <Shortcut keys={item.auxiliaryData.shortcut} />}
                </HStack>
            )}
            footer={
                <CommandPaletteFooter>
                    <HStack gap={4} vAlign="center">
                        <Hint keys="up" label="move" />
                        <Hint keys="enter" label="open or run" />
                        <HStack gap={1} vAlign="center">
                            <Kbd keys=">" />
                            <Text type="supporting">commands only</Text>
                        </HStack>
                        <Hint keys="escape" label="close" />
                    </HStack>
                </CommandPaletteFooter>
            }
        />
    );
}

function Hint({ keys, label }: { keys: string; label: string }) {
    return (
        <HStack gap={1} vAlign="center">
            <Kbd keys={keys} />
            <Text type="supporting">{label}</Text>
        </HStack>
    );
}
