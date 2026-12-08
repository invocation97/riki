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
            <Form action="/setup" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField label="Name" name="name" autoComplete="name" required error={errors.name} />
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            minLength={12}
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <SubmitButton processing={processing}>Create administrator</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
