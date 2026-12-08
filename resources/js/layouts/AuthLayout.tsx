import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: ReactNode;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-6 py-12 text-zinc-900">
            <main className="w-full max-w-sm">
                <p className="mb-8 text-sm font-semibold tracking-wide text-zinc-500 uppercase">Riki</p>
                <h1 className="text-2xl font-semibold">{title}</h1>
                {description && <p className="mt-2 text-sm text-zinc-600">{description}</p>}
                <div className="mt-8">{children}</div>
            </main>
        </div>
    );
}
