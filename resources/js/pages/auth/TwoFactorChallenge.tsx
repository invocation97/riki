import { Button } from '@astryxdesign/core/Button';
import { VStack } from '@astryxdesign/core/VStack';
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
            <Form action="/two-factor-challenge" method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        {usingRecoveryCode ? (
                            <TextField
                                key="recovery_code"
                                label="Recovery code"
                                name="recovery_code"
                                autoComplete="off"
                                hasAutoFocus
                                error={errors.code}
                            />
                        ) : (
                            <TextField
                                key="code"
                                label="Code"
                                name="code"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                hasAutoFocus
                                error={errors.code}
                            />
                        )}
                        <SubmitButton label="Log in" processing={processing} />
                    </VStack>
                )}
            </Form>

            <Button
                variant="ghost"
                label={usingRecoveryCode ? 'Use an authenticator code instead' : 'Use a recovery code instead'}
                onClick={() => setUsingRecoveryCode(!usingRecoveryCode)}
            />
        </AuthLayout>
    );
}
