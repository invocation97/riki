import { http } from '@inertiajs/react';

import { markContact } from '../../session';

type Body = Record<string, unknown>;

/** A request the server turned down, with the message to show for it. */
export class RequestError extends Error {
    /** Seconds until the server takes requests again, after too many. */
    retryAfter: number | null = null;

    constructor(
        message: string,
        readonly status: number,
        readonly body: Body,
    ) {
        super(message);
    }
}

/**
 * Sends JSON to the app without an Inertia visit, so the editor never reloads under the cursor.
 * Inertia's client adds the CSRF token from the XSRF cookie.
 */
export async function send<T = Body>(method: 'get' | 'post' | 'put' | 'delete', url: string, data?: Body): Promise<T> {
    try {
        const response = await http.getClient().request({
            method,
            url,
            data,
            headers: { Accept: 'application/json' },
        });

        markContact();

        return parse(response.data) as T;
    } catch (error) {
        const response = (error as { response?: { status: number; data: string } }).response;

        if (!response) {
            throw new RequestError('Riki could not be reached. Check your connection and try again.', 0, {});
        }

        markContact();

        const body = parse(response.data);
        const error_ = new RequestError(messageFrom(body, response.status), response.status, body);
        const retryAfter = Number((response as { headers?: Record<string, string> }).headers?.['retry-after']);

        if (response.status === 429 && Number.isFinite(retryAfter)) {
            error_.retryAfter = retryAfter;
        }

        throw error_;
    }
}

function parse(text: string): Body {
    if (!text) {
        return {};
    }

    try {
        return JSON.parse(text) as Body;
    } catch {
        return {};
    }
}

function messageFrom(body: Body, status: number): string {
    const errors = body.errors as Record<string, string | string[]> | undefined;
    const first = errors && Object.values(errors)[0];

    if (first) {
        return Array.isArray(first) ? first[0] : first;
    }

    if (typeof body.message === 'string' && body.message !== '') {
        return body.message;
    }

    if (status === 429) {
        return 'Too many requests. Wait a moment and try again.';
    }

    return status === 403 ? "You don't have permission to do that." : 'Something went wrong. Try again.';
}
