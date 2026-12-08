import { Form } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    qr_code: string;
    secret: string;
}

export default function TwoFactorEnrollment({ qr_code, secret }: Props) {
    return (
        <AuthLayout
            title="Set up two-factor authentication"
            description="Every account needs a second factor. Scan this code with an authenticator app, then enter the 6-digit code it shows."
        >
            <img
                src={qr_code}
                alt="QR code for your authenticator app"
                className="mx-auto size-48 rounded-md border border-zinc-200 bg-white p-2"
            />

            <div className="mt-4 text-sm text-zinc-600">
                <p>Can't scan it? Enter this key instead:</p>
                <code className="mt-1 block rounded-md bg-zinc-100 px-3 py-2 font-mono text-xs break-all text-zinc-900 select-all">
                    {secret}
                </code>
            </div>

            <Form action="/two-factor/enroll" method="post" className="mt-6 flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Code"
                            name="code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            pattern="[0-9]{6}"
                            maxLength={6}
                            required
                            error={errors.code}
                        />
                        <SubmitButton processing={processing}>Confirm</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
