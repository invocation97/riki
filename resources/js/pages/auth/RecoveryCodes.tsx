import { Link } from '@inertiajs/react';
import { useState } from 'react';

import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    codes: string[];
}

export default function RecoveryCodes({ codes }: Props) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(codes.join('\n'));
        setCopied(true);
    }

    return (
        <AuthLayout
            title="Save your recovery codes"
            description="Each code works once, if you lose access to your authenticator app. Store them somewhere safe. You won't see them again."
        >
            <ul className="grid grid-cols-2 gap-2 rounded-md bg-zinc-100 p-4 font-mono text-sm">
                {codes.map((code) => (
                    <li key={code} className="select-all">
                        {code}
                    </li>
                ))}
            </ul>

            <div className="mt-6 flex flex-col gap-3">
                <button
                    type="button"
                    onClick={copy}
                    className="w-full rounded-md border border-zinc-300 bg-white px-4 py-2 text-sm font-medium hover:bg-zinc-50"
                >
                    {copied ? 'Copied' : 'Copy codes'}
                </button>
                <Link
                    href="/"
                    className="w-full rounded-md bg-zinc-900 px-4 py-2 text-center text-sm font-medium text-white hover:bg-zinc-700"
                >
                    I've saved them
                </Link>
            </div>
        </AuthLayout>
    );
}
