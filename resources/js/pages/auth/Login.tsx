import { Form } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <Form action="/login" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            autoFocus
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <SubmitButton processing={processing}>Continue</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
