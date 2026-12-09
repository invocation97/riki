import { Code } from '@astryxdesign/core/Code';
import { Text } from '@astryxdesign/core/Text';
import { radiusVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { VStack } from '@astryxdesign/core/VStack';
import { Form } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    qr_code: string;
    secret: string;
}

const styles = stylex.create({
    qrCode: {
        alignSelf: 'center',
        padding: spacingVars['--spacing-2'],
        borderRadius: radiusVars['--radius-element'],
        // A QR code needs a white background to scan, in dark mode too.
        backgroundColor: 'white',
    },
    secret: {
        wordBreak: 'break-all',
        userSelect: 'all',
    },
});

export default function TwoFactorEnrollment({ qr_code, secret }: Props) {
    return (
        <AuthLayout
            title="Set up two-factor authentication"
            description="Every account needs a second factor. Scan this code with an authenticator app, then enter the 6-digit code it shows."
        >
            <img
                src={qr_code}
                alt="QR code for your authenticator app"
                width={192}
                height={192}
                {...stylex.props(styles.qrCode)}
            />

            <VStack gap={1}>
                <Text color="secondary" size="sm">
                    Can't scan it? Enter this key instead:
                </Text>
                <Code xstyle={styles.secret}>{secret}</Code>
            </VStack>

            <Form action="/two-factor/enroll" method="post">
                {({ errors, processing }) => (
                    <VStack gap={4}>
                        <TextField
                            label="Code"
                            name="code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            error={errors.code}
                        />
                        <SubmitButton label="Confirm" processing={processing} />
                    </VStack>
                )}
            </Form>
        </AuthLayout>
    );
}
