import type { IconType } from '@astryxdesign/core/Icon';
import {
    createContext,
    type Dispatch,
    type ReactNode,
    type SetStateAction,
    useContext,
    useMemo,
    useState,
} from 'react';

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

/** Which of the shell's overlays are open. The layout draws them; any screen may open them through the Shell. */
export interface ShellState {
    isPaletteOpen: boolean;
    setIsPaletteOpen: Dispatch<SetStateAction<boolean>>;
    /** The folder a new page starts in while its dialog is open: undefined while it's closed. */
    newPageFolder: string | null | undefined;
    setNewPageFolder: Dispatch<SetStateAction<string | null | undefined>>;
    /** Where a new folder starts out while its dialog is open: a folder's id, or null for the top level. */
    newFolderParent: string | null | undefined;
    setNewFolderParent: Dispatch<SetStateAction<string | null | undefined>>;
}

const ShellContext = createContext<Shell | null>(null);
const ShellStateContext = createContext<ShellState | null>(null);

/**
 * Holds the shell's overlays above every screen. A screen renders its own layout, so a provider inside the
 * layout would sit below the screen's own hooks and hand them nothing.
 */
export function ShellProvider({ children }: { children: ReactNode }) {
    const [isPaletteOpen, setIsPaletteOpen] = useState(false);
    const [newPageFolder, setNewPageFolder] = useState<string | null | undefined>(undefined);
    const [newFolderParent, setNewFolderParent] = useState<string | null | undefined>(undefined);

    const shell = useMemo<Shell>(
        () => ({
            openPalette: () => setIsPaletteOpen(true),
            newPage: (folderId) => setNewPageFolder(folderId ?? null),
            newFolder: (parentId) => setNewFolderParent(parentId),
        }),
        [],
    );
    const state = useMemo<ShellState>(
        () => ({
            isPaletteOpen,
            setIsPaletteOpen,
            newPageFolder,
            setNewPageFolder,
            newFolderParent,
            setNewFolderParent,
        }),
        [isPaletteOpen, newPageFolder, newFolderParent],
    );

    return (
        <ShellContext.Provider value={shell}>
            <ShellStateContext.Provider value={state}>{children}</ShellStateContext.Provider>
        </ShellContext.Provider>
    );
}

export function useShell(): Shell {
    const shell = useContext(ShellContext);

    if (!shell) {
        throw new Error('useShell needs a ShellProvider above it.');
    }

    return shell;
}

export function useShellState(): ShellState {
    const state = useContext(ShellStateContext);

    if (!state) {
        throw new Error('useShellState needs a ShellProvider above it.');
    }

    return state;
}
