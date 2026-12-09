import { Center } from '@astryxdesign/core/Center';
import { Divider } from '@astryxdesign/core/Divider';
import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <Center role="main" padding={6} minHeight="100vh">
            <HStack gap={4} vAlign="center">
                <Text size="lg" weight="medium">
                    {error.status}
                </Text>
                <Divider orientation="vertical" />
                <Text color="secondary" size="sm">
                    {error.message}
                </Text>
            </HStack>
        </Center>
    );
}
