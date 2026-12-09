import { VStack } from '@astryxdesign/core/VStack';
import { Form } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Create() {
    return (
        <AuthLayout
            title="Create the administrator"
            description="This account manages users and access. Next, you'll set up two-factor authentication."
        >
            <Form action="/setup" method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        <TextField label="Name" name="name" autoComplete="name" hasAutoFocus error={errors.name} />
                        <TextField label="Email" name="email" type="email" autoComplete="email" error={errors.email} />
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
                        <SubmitButton label="Create administrator" processing={processing} />
                    </VStack>
                )}
            </Form>
        </AuthLayout>
    );
}
