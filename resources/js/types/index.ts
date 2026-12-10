import '@inertiajs/core';

export type Role = 'admin' | 'member';

export type AccessLevel = 'reader' | 'editor' | 'manager';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: Role;
}

/** A folder as the navigation and breadcrumbs know it. */
export interface FolderSummary {
    id: string;
    name: string;
}

export interface FolderNode extends FolderSummary {
    parent_id: string | null;
    /** Pages in the folder beyond the ones the navigation lists. */
    more_pages: number;
    /** What the user may do here, including access carried down from the folders above. */
    access: AccessLevel | null;
}

/** A page as the navigation lists it. */
export interface PageLink {
    id: string;
    title: string;
    folder_id: string;
}

export interface Person {
    id: number;
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: AuthUser | null };
            folders: FolderNode[];
            nav_pages: PageLink[];
        };
        flashDataType: {
            invitation?: { email: string; url: string };
            toast?: string;
            /** A button on the toast, such as Undo, which posts to `href`. */
            toast_action?: { label: string; href: string };
        };
    }
}
