/** How long the server keeps a quiet session, in minutes. */
export const SESSION_MINUTES = 30;

let lastContact = Date.now();
const listeners = new Set<() => void>();

/** The server saw this tab just now, so its session starts counting again. */
export function markContact(): void {
    lastContact = Date.now();
    listeners.forEach((notify) => notify());
}

export function lastContactAt(): number {
    return lastContact;
}

export function onContact(notify: () => void): () => void {
    listeners.add(notify);

    return () => listeners.delete(notify);
}

/** Revealed values hide when the session is about to end, so they aren't left on an unattended screen. */
export const HIDE_SECRETS_EVENT = 'riki:hide-secrets';

export function hideAllSecrets(): void {
    window.dispatchEvent(new Event(HIDE_SECRETS_EVENT));
}
