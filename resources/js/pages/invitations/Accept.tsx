import { VStack } from '@astryxdesign/core/VStack';
import { Form, usePage } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    email: string;
    action: string;
}

export default function Accept({ email, action }: Props) {
    const { name } = usePage().props;

    return (
        <AuthLayout
            title={`Join ${name}`}
            description={`You were invited as ${email}. Choose a password, then set up two-factor authentication.`}
        >
            <Form action={action} method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        <TextField label="Name" name="name" autoComplete="name" hasAutoFocus error={errors.name} />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            description="At least 12 characters."
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                        />
                        <SubmitButton label="Create account" processing={processing} />
                    </VStack>
                )}
            </Form>
        </AuthLayout>
    );
}
