import { createContext, useContext } from 'react';

/** A secret stays masked until revealed, and each reveal is audited. A variable, such as a URL or username, is shown as is. */
export type SecretKind = 'secret' | 'variable';

export interface ShownSecret {
    id: string;
    kind: SecretKind;
    label: string;
    /** A variable's value. A secret's value only arrives when someone reveals it. */
    value: string | null;
}

export interface SecretsContextValue {
    canUpdate: boolean;
    /** A template holds placeholders only: each one asks for a value when someone starts a page from it. */
    isTemplate: boolean;
    /** The secrets stored on this page, by id. */
    secrets: ReadonlyMap<string, ShownSecret>;
    /** Where the secret's value is revealed. A page's history reveals the value it held then, or nothing if it had none. */
    revealUrl: (id: string) => string | null;
    /** Asks for the placeholder drawn inside `element`: its value on a page, its name in a template. */
    fill: (element: HTMLElement, label: string, kind: SecretKind) => void;
    /** Takes the secret or placeholder drawn inside `element` out of the text. */
    removeBlock: (element: HTMLElement) => void;
    edit: (id: string) => void;
    remove: (id: string) => void;
    /** Opens the values the secret has held. Left out where there's no history to show. */
    showHistory?: (id: string) => void;
    /** How many values the secret has held, for the Earlier values row. */
    valueCount?: (id: string) => number | undefined;
    /** The page's history, narrowed to the versions that changed this secret. */
    pageHistoryUrl?: (id: string) => string;
}

export const SecretsContext = createContext<SecretsContextValue | null>(null);

export function useSecrets(): SecretsContextValue {
    const secrets = useContext(SecretsContext);

    if (!secrets) {
        throw new Error('A secret can only be drawn inside a page editor.');
    }

    return secrets;
}
