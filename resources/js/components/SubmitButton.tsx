import type { ReactNode } from 'react';

interface Props {
    processing: boolean;
    children: ReactNode;
}

export default function SubmitButton({ processing, children }: Props) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="w-full rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-60"
        >
            {children}
        </button>
    );
}
