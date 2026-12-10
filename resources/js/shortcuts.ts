import { useEffect, useRef } from 'react';

/**
 * A keyboard shortcut, written the way Astryx's Kbd reads it: `mod+k`, `mod+shift+y`, `mod+alt+n`, `f2`, `?`,
 * or a sequence of two keys such as `g h`. `mod` is ⌘ on a Mac and Ctrl elsewhere.
 */
export interface Hotkey {
    keys: string;
    run: (event: KeyboardEvent) => void;
    /** Left false, the shortcut is ignored. */
    isEnabled?: boolean;
}

/** Keys without ⌘ or Ctrl would type into a field, so they only act outside text fields. */
function isTyping(event: KeyboardEvent): boolean {
    const target = event.target as HTMLElement | null;

    if (!target) {
        return false;
    }

    return target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName);
}

/** The key a press stands for, read from its physical key when Alt or Shift changed the character. */
function keyOf(event: KeyboardEvent): string {
    if (/^Key[A-Z]$/.test(event.code)) {
        return event.code.slice(3).toLowerCase();
    }

    if (/^Digit\d$/.test(event.code)) {
        return event.code.slice(5);
    }

    if (event.code === 'Backslash') {
        return '\\';
    }

    return event.key.toLowerCase();
}

function matches(combo: string, event: KeyboardEvent): boolean {
    const parts = combo.toLowerCase().split('+');
    const key = parts.at(-1) ?? '';
    const wantsMod = parts.includes('mod');
    const wantsShift = parts.includes('shift');
    const wantsAlt = parts.includes('alt');
    const hasMod = event.metaKey || event.ctrlKey;

    if (hasMod !== wantsMod || event.altKey !== wantsAlt) {
        return false;
    }

    // `?` and `/` are characters, whatever the keyboard needs to type them.
    if (key === '?' || key === '/') {
        return event.key === key;
    }

    return event.shiftKey === wantsShift && keyOf(event) === key;
}

/** Runs each shortcut when its keys are pressed anywhere on the page. */
export function useHotkeys(hotkeys: Hotkey[]): void {
    const latest = useRef(hotkeys);
    latest.current = hotkeys;

    useEffect(() => {
        let pending: string | null = null;
        let timer: ReturnType<typeof setTimeout> | undefined;

        const onKeyDown = (event: KeyboardEvent) => {
            if (event.defaultPrevented || event.isComposing) {
                return;
            }

            const typing = isTyping(event);

            for (const hotkey of latest.current) {
                if (hotkey.isEnabled === false) {
                    continue;
                }

                const steps = hotkey.keys.split(' ');
                const isChord = steps[0].includes('mod+') || /^f\d+$/.test(steps[0]) || steps[0] === 'escape';

                if (typing && !isChord) {
                    continue;
                }

                if (steps.length === 2) {
                    if (pending === steps[0] && matches(steps[1], event)) {
                        event.preventDefault();
                        pending = null;
                        hotkey.run(event);
                        return;
                    }

                    continue;
                }

                if (matches(steps[0], event)) {
                    event.preventDefault();
                    pending = null;
                    hotkey.run(event);
                    return;
                }
            }

            // The first key of a two-key shortcut waits a moment for the second.
            const starts = latest.current.some(
                (hotkey) =>
                    hotkey.isEnabled !== false &&
                    hotkey.keys.split(' ').length === 2 &&
                    matches(hotkey.keys.split(' ')[0], event),
            );

            if (!typing && starts) {
                pending = keyOf(event);
                clearTimeout(timer);
                timer = setTimeout(() => (pending = null), 1200);
            } else {
                pending = null;
            }
        };

        document.addEventListener('keydown', onKeyDown);

        return () => {
            document.removeEventListener('keydown', onKeyDown);
            clearTimeout(timer);
        };
    }, []);
}
