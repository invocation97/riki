import { Button } from '@astryxdesign/core/Button';
import { Divider } from '@astryxdesign/core/Divider';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { Form } from '@inertiajs/react';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <VStack minHeight="100vh">
            <HStack as="header" hAlign="between" vAlign="center" paddingInline={6} paddingBlock={3}>
                <Text type="label" color="secondary" weight="semibold">
                    Riki
                </Text>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <Button type="submit" variant="ghost" size="sm" label="Log out" isLoading={processing} />
                    )}
                </Form>
            </HStack>
            <Divider />
            <VStack as="main" gap={2} padding={6}>
                <Heading level={1}>Welcome, {name}</Heading>
                <Text color="secondary">Folders and pages will appear here.</Text>
            </VStack>
        </VStack>
    );
}
