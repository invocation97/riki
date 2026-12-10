import { HStack } from '@astryxdesign/core/HStack';
import { Kbd } from '@astryxdesign/core/Kbd';
import { Text } from '@astryxdesign/core/Text';

/** A shortcut as `useHotkeys` reads it. Kbd shows one chord, so a two-key sequence such as `g h` reads “G then H”. */
export default function Shortcut({ keys }: { keys: string }) {
    const steps = keys.split(' ');

    if (steps.length === 1) {
        return <Kbd keys={keys} />;
    }

    return (
        <HStack gap={1} vAlign="center">
            {steps.map((step, index) => (
                <HStack key={step + index} gap={1} vAlign="center">
                    {index > 0 && <Text type="supporting">then</Text>}
                    <Kbd keys={step} />
                </HStack>
            ))}
        </HStack>
    );
}
