import { Banner } from '@astryxdesign/core/Banner';
import { VStack } from '@astryxdesign/core/VStack';
import { Form, usePage } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    const { status } = usePage().props;

    return (
        <AuthLayout title="Log in">
            <Form action="/login" method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        {status && <Banner status="warning" title={status} collapsible={false} />}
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
