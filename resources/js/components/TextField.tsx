import { TextInput, type TextInputProps } from '@astryxdesign/core/TextInput';
import { useState } from 'react';

interface Props extends Omit<TextInputProps, 'value' | 'onChange' | 'htmlName' | 'status'> {
    name: string;
    error?: string;
}

// Astryx inputs are controlled. Holding the value here lets Inertia's <Form> read it from the DOM by name.
export default function TextField({ name, error, ...input }: Props) {
    const [value, setValue] = useState('');

    return (
        <TextInput
            htmlName={name}
            value={value}
            onChange={setValue}
            status={error ? { type: 'error', message: error } : undefined}
            statusVariant="detached"
            size="lg"
            {...input}
        />
    );
}
