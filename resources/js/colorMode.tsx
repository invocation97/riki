import { Theme } from '@astryxdesign/core/theme';
import { createContext, type ReactNode, useContext, useEffect, useMemo, useState } from 'react';

import { defaultThemeSlug, themes } from './astryx-themes';

export type ColorMode = 'light' | 'dark';

export interface ColorModeValue {
    /** The mode on screen now, whether chosen or taken from the system. */
    mode: ColorMode;
    toggle: () => void;
}

export const ColorModeContext = createContext<ColorModeValue>({ mode: 'light', toggle: () => {} });

export function useColorMode(): ColorModeValue {
    return useContext(ColorModeContext);
}

const KEY = 'riki-color-mode';

/** The mode this browser last chose, or null to follow the system. */
export function storedMode(): ColorMode | null {
    if (typeof localStorage === 'undefined') {
        return null;
    }

    const stored = localStorage.getItem(KEY);

    return stored === 'light' || stored === 'dark' ? stored : null;
}

export function storeMode(mode: ColorMode): void {
    localStorage.setItem(KEY, mode);
}

export function systemMode(): ColorMode {
    return typeof matchMedia !== 'undefined' && matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

/** Light or dark as this browser last chose, following the system until someone picks. */
export function ThemedApp({ children }: { children: ReactNode }) {
    const [chosen, setChosen] = useState<ColorMode | null>(null);
    const [system, setSystem] = useState<ColorMode>('light');

    useEffect(() => {
        setChosen(storedMode());
        setSystem(systemMode());

        const query = matchMedia('(prefers-color-scheme: dark)');
        const follow = () => setSystem(query.matches ? 'dark' : 'light');
        query.addEventListener('change', follow);

        return () => query.removeEventListener('change', follow);
    }, []);

    const mode = chosen ?? system;
    const value = useMemo(
        () => ({
            mode,
            toggle: () => {
                const next = mode === 'dark' ? 'light' : 'dark';
                storeMode(next);
                setChosen(next);
            },
        }),
        [mode],
    );

    return (
        <ColorModeContext.Provider value={value}>
            <Theme theme={themes[defaultThemeSlug]} mode={chosen ?? 'system'}>
                {children}
            </Theme>
        </ColorModeContext.Provider>
    );
}
