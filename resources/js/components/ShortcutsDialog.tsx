import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { Grid } from '@astryxdesign/core/Grid';
import { HStack } from '@astryxdesign/core/HStack';
import { Layout, LayoutContent } from '@astryxdesign/core/Layout';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';

import Shortcut from './Shortcut';

const GROUPS: { title: string; keys: [string, string][] }[] = [
    {
        title: 'Anywhere',
        keys: [
            ['mod+k', 'Search or run a command'],
            ['/', 'Search'],
            ['mod+alt+n', 'New page'],
            ['mod+\\', 'Collapse the sidebar'],
            ['?', 'These shortcuts'],
        ],
    },
    {
        title: 'Go to',
        keys: [
            ['g h', 'Home'],
            ['g t', 'Templates'],
            ['g x', 'Trash'],
            ['g m', 'Team'],
            ['g a', 'Audit log'],
        ],
    },
    {
        title: 'On a page',
        keys: [
            ['mod+s', 'Save'],
            ['mod+shift+y', 'History'],
            ['mod+shift+c', 'Copy as Markdown'],
            ['mod+shift+m', 'Move'],
            ['escape', 'Back to the page, from history'],
        ],
    },
    {
        title: 'On a focused secret',
        keys: [
            ['r', 'Reveal or hide'],
            ['c', 'Copy'],
            ['e', 'Edit'],
            ['backspace', 'Delete'],
        ],
    },
    {
        title: 'In a folder',
        keys: [
            ['f2', 'Rename'],
            ['mod+shift+m', 'Move'],
        ],
    },
];

export default function ShortcutsDialog({
    isOpen,
    onOpenChange,
}: {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
}) {
    return (
        <Dialog isOpen={isOpen} onOpenChange={onOpenChange} width={720}>
            <Layout
                height="auto"
                header={
                    <DialogHeader
                        title="Keyboard shortcuts"
                        subtitle="Every command is also in ⌘K. Keys without ⌘ don’t act while you type."
                        onOpenChange={onOpenChange}
                    />
                }
                content={
                    <LayoutContent>
                        <Grid columns={2} gap={6}>
                            {GROUPS.map((group) => (
                                <VStack key={group.title} gap={2}>
                                    <Text type="label">{group.title}</Text>
                                    {group.keys.map(([keys, label]) => (
                                        <HStack key={keys + label} gap={2} hAlign="between" vAlign="center">
                                            <Text>{label}</Text>
                                            <Shortcut keys={keys} />
                                        </HStack>
                                    ))}
                                </VStack>
                            ))}
                        </Grid>
                    </LayoutContent>
                }
            />
        </Dialog>
    );
}
