import type { AccessLevel, Role } from './types';

export const ROLE_LABELS: Record<Role, string> = {
    admin: 'Admin',
    member: 'Member',
};

export const ACCESS_LABELS: Record<AccessLevel, string> = {
    reader: 'Reader',
    editor: 'Editor',
    manager: 'Manager',
};

export const ACCESS_OPTIONS: { value: AccessLevel; label: string; description: string }[] = [
    { value: 'reader', label: 'Reader', description: 'Can read pages' },
    { value: 'editor', label: 'Editor', description: 'Can add and edit pages' },
    { value: 'manager', label: 'Manager', description: 'Can add folders and decide who has access' },
];

// A fixed locale and timezone keep server and browser renders identical.
const DATE = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeZone: 'UTC' });

export function formatDate(timestamp: string): string {
    return DATE.format(new Date(timestamp));
}

const DATE_TIME = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' });

export function formatDateTime(timestamp: string): string {
    return `${DATE_TIME.format(new Date(timestamp))} UTC`;
}

const WEEKDAY = new Intl.DateTimeFormat('en', { weekday: 'long' });
const DAY = new Intl.DateTimeFormat('en', { weekday: 'long', day: 'numeric', month: 'long' });
const TIME = new Intl.DateTimeFormat('en', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });

/** The day a moment fell on, in the reader's time zone: Today, Yesterday, a weekday this week, or a date. */
export function dayLabel(timestamp: string, now = new Date()): string {
    const date = new Date(timestamp);
    const days = Math.round((startOfDay(now) - startOfDay(date)) / 86_400_000);

    if (days === 0) {
        return 'Today';
    }

    if (days === 1) {
        return 'Yesterday';
    }

    return days < 7 ? WEEKDAY.format(date) : DAY.format(date);
}

/** When something happened, in the reader's time zone, to follow a verb: “today at 14:05”, “on Monday at 09:20”. */
export function momentOf(timestamp: string, now = new Date()): string {
    const day = dayLabel(timestamp, now);
    const when = day === 'Today' || day === 'Yesterday' ? day.toLowerCase() : `on ${day}`;

    return `${when} at ${timeOf(timestamp)}`;
}

function startOfDay(date: Date): number {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** The time of day, as 09:20, in the reader's time zone. */
export function timeOf(timestamp: string): string {
    return TIME.format(new Date(timestamp));
}

/** Editors and managers add pages. */
export function canAddPages(folder: { access: AccessLevel | null }): boolean {
    return folder.access === 'editor' || folder.access === 'manager';
}

/** Managers add, rename and move folders. */
export function canManage(folder: { access: AccessLevel | null }): boolean {
    return folder.access === 'manager';
}

export interface DiffLine {
    change: 'kept' | 'added' | 'removed';
    text: string;
}

/** The lines `after` added to `before` and removed from it, in order, by their longest common run. */
export function diffLines(before: string, after: string): DiffLine[] {
    const a = before === '' ? [] : before.split('\n');
    const b = after === '' ? [] : after.split('\n');
    // common[i][j] is how many lines a[i..] and b[j..] share in order.
    const common = Array.from({ length: a.length + 1 }, () => Array.from<number>({ length: b.length + 1 }).fill(0));

    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            common[i][j] = a[i] === b[j] ? common[i + 1][j + 1] + 1 : Math.max(common[i + 1][j], common[i][j + 1]);
        }
    }

    const lines: DiffLine[] = [];
    let i = 0;
    let j = 0;

    while (i < a.length && j < b.length) {
        if (a[i] === b[j]) {
            lines.push({ change: 'kept', text: a[i] });
            i++;
            j++;
        } else if (common[i + 1][j] >= common[i][j + 1]) {
            lines.push({ change: 'removed', text: a[i++] });
        } else {
            lines.push({ change: 'added', text: b[j++] });
        }
    }

    lines.push(...a.slice(i).map((text) => ({ change: 'removed' as const, text })));
    lines.push(...b.slice(j).map((text) => ({ change: 'added' as const, text })));

    return lines;
}
