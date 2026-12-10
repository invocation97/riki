import { Button } from '@astryxdesign/core/Button';

import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    message: string;
}

export default function Unavailable({ message }: Props) {
    return (
        <AuthLayout title="This invitation can't be used" description={message}>
            <Button label="Go to log in" size="lg" width="100%" href="/login" />
        </AuthLayout>
    );
}
