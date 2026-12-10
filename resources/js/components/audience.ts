import { useEffect, useState } from 'react';

import { send } from './editor/api';

export interface Person {
    id: number;
    name: string;
}

// Asked once per folder while the tab is open: a dialog asks again each time the user picks another folder.
const known = new Map<string, Promise<Person[]>>();

function audienceOf(folderId: string): Promise<Person[]> {
    let people = known.get(folderId);

    if (!people) {
        people = send<{ people: Person[] }>('get', `/folders/${folderId}/audience`).then((answer) => answer.people);
        people.catch(() => known.delete(folderId));
        known.set(folderId, people);
    }

    return people;
}

/** Everyone who can open the folder, or null while that's being asked. */
export function useAudience(folderId: string | null | undefined): Person[] | null {
    const [answer, setAnswer] = useState<{ folderId: string; people: Person[] } | null>(null);

    useEffect(() => {
        if (!folderId) {
            return;
        }

        let isCurrent = true;
        audienceOf(folderId)
            .then((people) => isCurrent && setAnswer({ folderId, people }))
            .catch(() => {});

        return () => {
            isCurrent = false;
        };
    }, [folderId]);

    return answer && answer.folderId === folderId ? answer.people : null;
}

/** “Ana and Luka”, “Ana, Luka and Mara”. */
export function names(people: Person[]): string {
    const list = people.map((person) => person.name);

    return list.length <= 1 ? (list[0] ?? '') : `${list.slice(0, -1).join(', ')} and ${list.at(-1)}`;
}
