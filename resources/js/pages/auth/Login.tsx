import { VStack } from '@astryxdesign/core/VStack';
import { Form } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <Form action="/login" method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            hasAutoFocus
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <SubmitButton label="Continue" processing={processing} />
                    </VStack>
                )}
            </Form>
        </AuthLayout>
    );
}
