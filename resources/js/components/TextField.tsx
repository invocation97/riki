import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function TextField({ label, name, error, ...input }: Props) {
    return (
        <label className="flex flex-col gap-1.5 text-sm">
            <span className="font-medium">{label}</span>
            <input
                name={name}
                aria-invalid={error ? true : undefined}
                className="rounded-md border border-zinc-300 bg-white px-3 py-2 outline-none focus:border-zinc-900 aria-invalid:border-red-600"
                {...input}
            />
            {error && <span className="text-red-600">{error}</span>}
        </label>
    );
}
