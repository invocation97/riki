import { colorVars, typeScaleVars, typographyVars } from '@astryxdesign/core/theme/tokens.stylex';
import * as stylex from '@stylexjs/stylex';
import type { Ref } from 'react';

// Astryx has no borderless field, and a document's title should read as the heading it becomes.
const styles = stylex.create({
    input: {
        width: '100%',
        minWidth: 0,
        padding: 0,
        margin: 0,
        borderWidth: 0,
        outline: 'none',
        backgroundColor: 'transparent',
        color: colorVars['--color-text-primary'],
        '::placeholder': {
            color: colorVars['--color-text-disabled'],
        },
    },
    title: {
        fontFamily: typographyVars['--font-family-heading'],
        fontSize: typeScaleVars['--text-heading-1-size'],
        fontWeight: typeScaleVars['--text-heading-1-weight'],
        lineHeight: typeScaleVars['--text-heading-1-leading'],
    },
    subtitle: {
        fontFamily: typographyVars['--font-family-body'],
        fontSize: typeScaleVars['--text-body-size'],
        lineHeight: typeScaleVars['--text-body-leading'],
        color: colorVars['--color-text-secondary'],
    },
});

interface Props {
    ref?: Ref<HTMLInputElement>;
    label: string;
    placeholder: string;
    value: string;
    variant?: 'title' | 'subtitle';
    onChange: (value: string) => void;
    /** Enter moves on to what comes next, as it does in a document. */
    onEnter: () => void;
}

export default function TitleInput({ ref, label, placeholder, value, variant = 'title', onChange, onEnter }: Props) {
    return (
        <input
            ref={ref}
            aria-label={label}
            placeholder={placeholder}
            value={value}
            maxLength={255}
            onChange={(event) => onChange(event.target.value)}
            onKeyDown={(event) => {
                if (event.key === 'Enter') {
                    event.preventDefault();
                    onEnter();
                }
            }}
            {...stylex.props(styles.input, styles[variant])}
        />
    );
}
