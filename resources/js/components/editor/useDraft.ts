import { router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import { RequestError, send } from './api';

export type SaveStatus =
    | { kind: 'saved' }
    | { kind: 'unsaved' }
    | { kind: 'saving' }
    | { kind: 'failed'; message: string }
    | { kind: 'conflict'; updatedBy: string | null };

type Draft = Record<string, string>;

/** A visit the user started while there were unsaved changes, held until they decide. */
type PendingVisit = { url: URL; method: 'get' };

/**
 * The newest revision this tab saved of each document, by the URL it saves to. Inertia restores a screen from
 * history with the props it first had, so this is how a revisited document knows its props are older than
 * what was saved since.
 */
const savedRevisions = new Map<string, number>();

export function isStale(url: string, revision: number): boolean {
    return (savedRevisions.get(url) ?? revision) > revision;
}

function same(a: Draft, b: Draft): boolean {
    return Object.keys(a).every((key) => a[key] === b[key]);
}

interface Options<T> {
    /** Shapes the draft into what the server accepts, such as filling in a cleared title. */
    prepare?: (draft: T) => Draft;
    /** Runs after each save with what was saved. */
    onSaved?: (draft: T) => void;
    /** Runs with the last saved copy when the user leaves and lets their changes go. */
    onAbandon?: (saved: T) => void;
}

/**
 * Keeps the editor's copy of a document apart from the saved one until the user saves it to `url`.
 * Each save names the revision it builds on, so a save made over someone else's is refused instead of
 * overwriting it, and leaving with unsaved changes asks first.
 */
export function useDraft<T extends Draft>(url: string, initial: T, initialRevision: number, options: Options<T> = {}) {
    const [status, setStatus] = useState<SaveStatus>({ kind: 'saved' });
    const [leaving, setLeaving] = useState<PendingVisit | null>(null);
    const latest = useRef<T>(initial);
    const saved = useRef<T>(initial);
    const revision = useRef(initialRevision);
    const inFlight = useRef<Promise<boolean> | null>(null);
    const isConflicted = useRef(false);
    const mayLeave = useRef(false);
    const callbacks = useRef(options);
    callbacks.current = options;

    const hasChanges = useCallback(() => !same(latest.current, saved.current), []);

    const change = useCallback(
        (changes: Partial<T>) => {
            latest.current = { ...latest.current, ...changes };

            if (!isConflicted.current) {
                setStatus((current) =>
                    current.kind === 'saving' || current.kind === 'failed'
                        ? current
                        : hasChanges()
                          ? { kind: 'unsaved' }
                          : { kind: 'saved' },
                );
            }
        },
        [hasChanges],
    );

    const save = useCallback(async (): Promise<boolean> => {
        if (inFlight.current) {
            return inFlight.current;
        }

        if (isConflicted.current) {
            return false;
        }

        if (!hasChanges()) {
            return true;
        }

        const draft = latest.current;
        const { prepare = (value: T) => value } = callbacks.current;
        setStatus({ kind: 'saving' });

        inFlight.current = send<{ revision: number }>('put', url, { ...prepare(draft), revision: revision.current })
            .then((response) => {
                revision.current = response.revision;
                savedRevisions.set(url, response.revision);
                saved.current = draft;
                setStatus(hasChanges() ? { kind: 'unsaved' } : { kind: 'saved' });
                callbacks.current.onSaved?.(draft);

                return true;
            })
            .catch((error: unknown) => {
                if (error instanceof RequestError && error.status === 409) {
                    isConflicted.current = true;
                    setStatus({ kind: 'conflict', updatedBy: (error.body.updated_by as string | null) ?? null });
                } else {
                    setStatus({ kind: 'failed', message: (error as Error).message });
                }

                return false;
            })
            .finally(() => {
                inFlight.current = null;
            });

        return inFlight.current;
    }, [url, hasChanges]);

    useEffect(() => {
        const saveShortcut = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's') {
                event.preventDefault();
                void save();
            }
        };

        // Going elsewhere in Riki waits for a decision about the changes. Saving, deleting or reloading
        // this screen is not leaving it.
        const removeBefore = router.on('before', (event) => {
            const { visit } = event.detail;

            if (
                mayLeave.current ||
                visit.method !== 'get' ||
                visit.url.pathname === window.location.pathname ||
                !hasChanges()
            ) {
                return;
            }

            event.preventDefault();
            setLeaving({ url: visit.url, method: 'get' });
        });

        const warn = (event: BeforeUnloadEvent) => {
            if (hasChanges() && !mayLeave.current) {
                event.preventDefault();
            }
        };

        window.addEventListener('keydown', saveShortcut);
        window.addEventListener('beforeunload', warn);

        return () => {
            removeBefore();
            window.removeEventListener('keydown', saveShortcut);
            window.removeEventListener('beforeunload', warn);
        };
    }, [save, hasChanges]);

    /** Goes where the user was heading, letting the changes go. */
    const leave = useCallback(() => {
        if (leaving === null) {
            return;
        }

        mayLeave.current = true;
        callbacks.current.onAbandon?.(saved.current);
        setLeaving(null);
        router.visit(leaving.url.href);
    }, [leaving]);

    const stay = useCallback(() => setLeaving(null), []);

    return { status, change, save, latest, saved, leaving, leave, stay };
}
