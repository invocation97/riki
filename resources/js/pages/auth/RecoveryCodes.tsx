import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { Code } from '@astryxdesign/core/Code';
import { VStack } from '@astryxdesign/core/VStack';
import { Link } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useState } from 'react';

import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    codes: string[];
}

const styles = stylex.create({
    code: {
        userSelect: 'all',
    },
});

export default function RecoveryCodes({ codes }: Props) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(codes.join('\n'));
        setCopied(true);
    }

    return (
        <AuthLayout
            title="Save your recovery codes"
            description="Each code works once, if you lose access to your authenticator app. Store them somewhere safe. You won't see them again."
        >
            <Card variant="muted">
                <VStack gap={1}>
                    {codes.map((code) => (
                        <Code key={code} xstyle={styles.code}>
                            {code}
                        </Code>
                    ))}
                </VStack>
            </Card>

            <VStack gap={3}>
                <Button label={copied ? 'Copied' : 'Copy codes'} clickAction={copy} size="lg" width="100%" />
                <Button label="I've saved them" variant="primary" href="/" as={Link} size="lg" width="100%" />
            </VStack>
        </AuthLayout>
    );
}
