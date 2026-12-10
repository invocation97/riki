import { Selector, type SelectorProps } from '@astryxdesign/core/Selector';
import { useState } from 'react';

interface Props extends Omit<SelectorProps, 'value' | 'onChange' | 'htmlName' | 'status' | 'hasClear'> {
    name: string;
    defaultValue: string;
    error?: string;
}

export default function SelectField({ name, defaultValue, error, ...input }: Props) {
    const [value, setValue] = useState(defaultValue);

    return (
        <Selector
            htmlName={name}
            value={value}
            onChange={(next) => setValue(next ?? defaultValue)}
            status={error ? { type: 'error', message: error } : undefined}
            size="lg"
            {...input}
        />
    );
}
