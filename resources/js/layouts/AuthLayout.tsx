import { Card } from '@astryxdesign/core/Card';
import { Center } from '@astryxdesign/core/Center';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: ReactNode;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    return (
        <Center role="main" padding={6} minHeight="100vh">
            <VStack gap={4} width="100%" maxWidth={400}>
                <Text type="label" color="secondary" weight="semibold">
                    Riki
                </Text>
                <Card padding={8}>
                    <VStack gap={5}>
                        <VStack gap={1}>
                            <Heading level={2} accessibilityLevel={1}>
                                {title}
                            </Heading>
                            {description && (
                                <Text color="secondary" size="sm">
                                    {description}
                                </Text>
                            )}
                        </VStack>
                        {children}
                    </VStack>
                </Card>
            </VStack>
        </Center>
    );
}
