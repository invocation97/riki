import type { IconType } from '@astryxdesign/core/Icon';
import { createContext, useContext } from 'react';

/**
 * Something a screen lets the user do. The same list fills the header's ⋯ menu, the command palette and
 * the keyboard shortcuts, so a command is never in one place and missing from another.
 */
export interface Command {
    id: string;
    label: string;
    icon?: IconType;
    /** As Kbd reads it, such as `mod+shift+y`. */
    shortcut?: string;
    run: () => void;
    isDestructive?: boolean;
    /** Left false, the command is in the palette and on its shortcut, but not in the ⋯ menu. */
    isInMenu?: boolean;
    /** A muted note in the menu, such as why a command can't be used yet. */
    description?: string;
    isDisabled?: boolean;
}

/** What the app shell opens for a screen: the palette, and the dialogs that create pages and folders. */
export interface Shell {
    openPalette: () => void;
    /** Opens the new page dialog, starting in the given folder. */
    newPage: (folderId?: string) => void;
    /** Opens the new folder dialog, starting inside the given folder, or at the top level with null. */
    newFolder: (parentId: string | null) => void;
}

export const ShellContext = createContext<Shell>({ openPalette: () => {}, newPage: () => {}, newFolder: () => {} });

export function useShell(): Shell {
    return useContext(ShellContext);
}
