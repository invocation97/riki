import { Form } from '@inertiajs/react';
import { useState } from 'react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function TwoFactorChallenge() {
    const [usingRecoveryCode, setUsingRecoveryCode] = useState(false);

    return (
        <AuthLayout
            title="Two-factor authentication"
            description={
                usingRecoveryCode
                    ? 'Enter one of the recovery codes you saved when you set up two-factor authentication.'
                    : 'Enter the 6-digit code from your authenticator app.'
            }
        >
            <Form action="/two-factor-challenge" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        {usingRecoveryCode ? (
                            <TextField
                                key="recovery_code"
                                label="Recovery code"
                                name="recovery_code"
                                autoComplete="off"
                                autoFocus
                                required
                                error={errors.code}
                            />
                        ) : (
                            <TextField
                                key="code"
                                label="Code"
                                name="code"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                pattern="[0-9]{6}"
                                maxLength={6}
                                autoFocus
                                required
                                error={errors.code}
                            />
                        )}
                        <SubmitButton processing={processing}>Log in</SubmitButton>
                    </>
                )}
            </Form>

            <button
                type="button"
                onClick={() => setUsingRecoveryCode(!usingRecoveryCode)}
                className="mt-6 text-sm text-zinc-600 underline underline-offset-4 hover:text-zinc-900"
            >
                {usingRecoveryCode ? 'Use an authenticator code instead' : 'Use a recovery code instead'}
            </button>
        </AuthLayout>
    );
}
