import { Field } from '@astryxdesign/core/Field';
import { Icon } from '@astryxdesign/core/Icon';
import { ScrollableArea } from '@astryxdesign/core/ScrollableArea';
import { Text } from '@astryxdesign/core/Text';
import { TreeList, type TreeListItemData } from '@astryxdesign/core/TreeList';
import { FolderIcon, HomeIcon } from '@heroicons/react/24/outline';
import { FolderIcon as SelectedFolderIcon } from '@heroicons/react/24/solid';
import * as stylex from '@stylexjs/stylex';
import { useId } from 'react';

import type { FolderNode } from '../types';

/** The top of the tree, for folders that sit beside "Getting started" rather than inside a folder. */
export const TOP_LEVEL = 'top-level';

const styles = stylex.create({
    tree: {
        maxHeight: 'min(18rem, 40dvh)',
    },
});

interface Props {
    label: string;
    description?: string;
    folders: FolderNode[];
    /** The chosen folder's id, or TOP_LEVEL. */
    value: string | null;
    onChange: (value: string) => void;
    /** Whether something may go into this folder. Folders that fail it stay visible, so the tree keeps its shape. */
    canPick: (folder: FolderNode) => boolean;
    /** Offers the top level itself as a place, when null means top level is not allowed at all. */
    topLevel?: { canPick: boolean } | null;
    /** Where the thing being placed is now, marked “current”. */
    currentId?: string;
    /** Narrows the tree to folders whose name holds these words, with the folders above them. */
    filter?: string;
    error?: string;
}

/** The folder tree, fully open, with one folder to choose. */
export default function FolderPicker({
    label,
    description,
    folders,
    value,
    onChange,
    canPick,
    topLevel = null,
    currentId,
    filter = '',
    error,
}: Props) {
    const labelId = useId();
    const byId = new Set(folders.map((folder) => folder.id));
    const words = filter.toLowerCase().split(/\s+/).filter(Boolean);
    const matches = (folder: FolderNode): boolean =>
        words.every((word) => folder.name.toLowerCase().includes(word)) ||
        folders.some((child) => child.parent_id === folder.id && matches(child));

    const item = (folder: FolderNode): TreeListItemData => {
        const isSelected = value === folder.id;
        const children = folders
            .filter((child) => child.parent_id === folder.id && (words.length === 0 || matches(child)))
            .map(item);

        return {
            id: folder.id,
            label: folder.name,
            endContent: folder.id === currentId ? <Text type="supporting">current</Text> : undefined,
            startContent: <Icon icon={isSelected ? SelectedFolderIcon : FolderIcon} size="sm" color="secondary" />,
            isSelected,
            isDisabled: !canPick(folder),
            isExpanded: true,
            onClick: () => onChange(folder.id),
            children: children.length > 0 ? children : undefined,
        };
    };

    // A member's tree starts wherever their access does, which need not be the top level.
    const roots = folders
        .filter((folder) => !folder.parent_id || !byId.has(folder.parent_id))
        .filter((folder) => words.length === 0 || matches(folder))
        .map(item);

    const items: TreeListItemData[] = topLevel
        ? [
              {
                  id: TOP_LEVEL,
                  label: 'Top level',
                  description: 'admins only',
                  startContent: <Icon icon={HomeIcon} size="sm" color="secondary" />,
                  isSelected: value === TOP_LEVEL,
                  isDisabled: !topLevel.canPick,
                  isExpanded: true,
                  onClick: () => onChange(TOP_LEVEL),
                  children: roots.length > 0 ? roots : undefined,
              },
          ]
        : roots;

    return (
        <Field
            label={label}
            inputID={labelId}
            labelID={labelId}
            isGroupLabel
            description={description}
            status={error ? { type: 'error', message: error } : undefined}
        >
            <ScrollableArea label={label} xstyle={styles.tree}>
                <TreeList items={items} density="compact" />
            </ScrollableArea>
        </Field>
    );
}
