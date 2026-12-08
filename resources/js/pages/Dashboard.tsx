import { Form } from '@inertiajs/react';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <header className="flex items-center justify-between border-b border-zinc-200 bg-white px-6 py-4">
                <span className="text-sm font-semibold tracking-wide text-zinc-500 uppercase">Riki</span>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="text-sm text-zinc-600 hover:text-zinc-900"
                        >
                            Log out
                        </button>
                    )}
                </Form>
            </header>
            <main className="px-6 py-10">
                <h1 className="text-2xl font-semibold">Welcome, {name}</h1>
                <p className="mt-2 text-sm text-zinc-600">Folders and pages will appear here.</p>
            </main>
        </div>
    );
}
