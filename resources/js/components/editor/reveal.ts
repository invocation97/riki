import { useToast } from '@astryxdesign/core/Toast';
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from 'react';

import { HIDE_SECRETS_EVENT } from '../../session';
import { RequestError } from './api';

/** How long a revealed value stays on screen. */
const SHOWN_FOR_S = 30;
/** How long a copied value stays on the clipboard. */
export const CLIPBOARD_FOR_S = 60;
/** How long a block says it copied, before going back to its Copy button. */
const COPIED_FOR_MS = 4_000;

// The server counts reveals per person, not per secret, so once it says to wait every block waits.
let blockedUntil = 0;
const listeners = new Set<() => void>();

function block(seconds: number) {
    blockedUntil = Date.now() + seconds * 1000;
    listeners.forEach((notify) => notify());
}

function subscribe(notify: () => void) {
    listeners.add(notify);

    return () => listeners.delete(notify);
}

/** Ticks once a second while `isOn`, so countdowns redraw. */
function useNow(isOn: boolean): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        if (!isOn) {
            return;
        }

        setNow(Date.now());
        const timer = setInterval(() => setNow(Date.now()), 1000);

        return () => clearInterval(timer);
    }, [isOn]);

    return now;
}

/** Seconds until reveals are allowed again, or 0 when they are. */
export function useRevealBlock(): number {
    const until = useSyncExternalStore(
        subscribe,
        () => blockedUntil,
        () => 0,
    );
    const now = useNow(until > Date.now());

    return Math.max(0, Math.ceil((until - now) / 1000));
}

/**
 * A secret's value on screen: fetched when revealed, hidden again after 30 seconds, when the window loses
 * focus or the tab is hidden, and when the session is about to end.
 */
export function useReveal(fetchValue: () => Promise<string>) {
    const showToast = useToast();
    const [value, setValue] = useState<string | null>(null);
    const [hidesAt, setHidesAt] = useState(0);
    const [isRevealing, setIsRevealing] = useState(false);
    const [copiedAt, setCopiedAt] = useState(0);
    /** This block asked while reveals were refused, so it explains why. */
    const [wasRefused, setWasRefused] = useState(false);
    const blockedFor = useRevealBlock();
    const now = useNow(value !== null || copiedAt > 0);
    const latestFetch = useRef(fetchValue);
    latestFetch.current = fetchValue;

    useEffect(() => {
        if (blockedFor === 0) {
            setWasRefused(false);
        }
    }, [blockedFor]);

    const hide = useCallback(() => {
        setValue(null);
        setHidesAt(0);
    }, []);

    useEffect(() => {
        if (value !== null && now >= hidesAt) {
            hide();
        }

        if (copiedAt > 0 && now - copiedAt >= COPIED_FOR_MS) {
            setCopiedAt(0);
        }
    }, [now, value, hidesAt, copiedAt, hide]);

    useEffect(() => {
        if (value === null) {
            return;
        }

        const onVisibility = () => document.hidden && hide();
        window.addEventListener(HIDE_SECRETS_EVENT, hide);
        window.addEventListener('blur', hide);
        document.addEventListener('visibilitychange', onVisibility);

        return () => {
            window.removeEventListener(HIDE_SECRETS_EVENT, hide);
            window.removeEventListener('blur', hide);
            document.removeEventListener('visibilitychange', onVisibility);
        };
    }, [value, hide]);

    const fail = useCallback(
        (error: unknown) => {
            if (error instanceof RequestError && error.status === 429) {
                block(error.retryAfter ?? 60);
                setWasRefused(true);
                return;
            }

            showToast({ body: (error as Error).message, type: 'error' });
        },
        [showToast],
    );

    const reveal = useCallback(async () => {
        if (blockedUntil > Date.now()) {
            setWasRefused(true);
            return;
        }

        setIsRevealing(true);

        try {
            setValue(await latestFetch.current());
            setHidesAt(Date.now() + SHOWN_FOR_S * 1000);
        } catch (error) {
            fail(error);
        } finally {
            setIsRevealing(false);
        }
    }, [fail]);

    const toggle = useCallback(() => (value === null ? reveal() : hide()), [value, reveal, hide]);

    /** Copies without showing the value, and takes it off the clipboard again a minute later. */
    const copy = useCallback(async () => {
        try {
            const text = value ?? (await copyFetched(latestFetch.current));

            if (value !== null) {
                await navigator.clipboard.writeText(value);
            }

            setCopiedAt(Date.now());
            clearLater(text);
        } catch (error) {
            fail(error);
        }
    }, [value, fail]);

    return {
        value,
        isRevealing,
        toggle,
        hide,
        copy,
        /** Seconds until the shown value hides. */
        hidesIn: value === null ? 0 : Math.max(0, Math.ceil((hidesAt - now) / 1000)),
        isCopied: copiedAt > 0,
        /** Seconds until reveals are allowed again, after too many. */
        blockedFor,
        /** This block was refused a reveal, and reveals are still blocked. */
        isRefused: wasRefused && blockedFor > 0,
    };
}

/**
 * Handing the clipboard a promise keeps the click's permission while the value loads, which Safari needs.
 * Resolves with the copied text.
 */
async function copyFetched(fetchValue: () => Promise<string>): Promise<string> {
    const text = fetchValue();
    await navigator.clipboard.write([
        new ClipboardItem({ 'text/plain': text.then((value) => new Blob([value], { type: 'text/plain' })) }),
    ]);

    return text;
}

function clearLater(text: string) {
    setTimeout(async () => {
        // Something copied since is left alone. A browser that won't let the page read the clipboard
        // gets it cleared regardless, since the secret is more likely still on it.
        const current = await navigator.clipboard.readText().catch(() => text);

        if (current === text) {
            await navigator.clipboard.writeText('').catch(() => {});
        }
    }, CLIPBOARD_FOR_S * 1000);
}
