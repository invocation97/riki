import { Button } from '@astryxdesign/core/Button';
import { CheckboxInput } from '@astryxdesign/core/CheckboxInput';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Layout, LayoutContent, LayoutFooter } from '@astryxdesign/core/Layout';
import { SegmentedControl, SegmentedControlItem } from '@astryxdesign/core/SegmentedControl';
import { Selector } from '@astryxdesign/core/Selector';
import { Text } from '@astryxdesign/core/Text';
import { TextArea } from '@astryxdesign/core/TextArea';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { LockClosedIcon, SparklesIcon, VariableIcon } from '@heroicons/react/24/outline';
import { type FormEvent, useState } from 'react';

import { RequestError } from './api';
import type { SecretKind } from './SecretsContext';

export interface SecretRequest {
    /** A new secret needs a value; an existing one keeps its value when the field is left empty. */
    mode: 'create' | 'edit';
    kind: SecretKind;
    label: string;
    /** A variable's current value, to change in place. A secret's value is never put in the form. */
    value?: string;
    /** A template's placeholder has only a name; its value is asked for on each page made from the template. */
    isPlaceholder?: boolean;
}

export interface SecretAnswer {
    kind: SecretKind;
    label: string;
    /** Empty when the value stays as it is. */
    value: string;
}

interface Props {
    request: SecretRequest | null;
    onClose: () => void;
    onSave: (answer: SecretAnswer) => Promise<void>;
}

export default function SecretDialog({ request, onClose, onSave }: Props) {
    return (
        <Dialog isOpen={request !== null} onOpenChange={(isOpen) => !isOpen && onClose()} purpose="form" width={480}>
            {/* Remounting per request starts every opening with fresh fields. */}
            {request && (
                <SecretForm
                    key={`${request.mode}:${request.kind}:${request.label}`}
                    request={request}
                    onClose={onClose}
                    onSave={onSave}
                />
            )}
        </Dialog>
    );
}

function SecretForm({ request, onClose, onSave }: Props & { request: SecretRequest }) {
    const [kind, setKind] = useState<SecretKind>(request.kind);
    const [label, setLabel] = useState(request.label);
    const [value, setValue] = useState(request.value ?? '');
    const [error, setError] = useState<{ field: 'label' | 'value' | null; message: string } | null>(null);
    const [isSaving, setIsSaving] = useState(false);
    const isNew = request.mode === 'create';
    const isPlaceholder = request.isPlaceholder ?? false;
    // Readers see a variable's value without a reveal, so a secret's hidden value can't carry over.
    const needsValue = !isPlaceholder && (isNew || (request.kind === 'secret' && kind === 'variable'));

    const submit = async (event: FormEvent) => {
        event.preventDefault();

        if (label.trim() === '') {
            setError({
                field: 'label',
                message: `Give the ${kind} a name, such as "${kind === 'secret' ? 'Password' : 'Username'}".`,
            });
            return;
        }

        if (needsValue && value === '') {
            setError({
                field: 'value',
                message: !isNew
                    ? "Enter the variable's value. The secret's value stays hidden, so it isn't carried over."
                    : kind === 'secret'
                      ? 'Enter the value to keep, or generate one.'
                      : 'Enter the value to keep.',
            });
            return;
        }

        setIsSaving(true);

        try {
            // A variable's form starts with its value, so an untouched one is left as it is.
            await onSave({ kind, label: label.trim(), value: value === request.value ? '' : value });
        } catch (failure) {
            const field = failure instanceof RequestError ? fieldOf(failure) : null;
            setError({ field, message: (failure as Error).message });
            setIsSaving(false);
        }
    };

    const status = (field: 'label' | 'value') =>
        error?.field === field ? { type: 'error' as const, message: error.message } : undefined;

    return (
        <form onSubmit={submit}>
            <Layout
                height="auto"
                header={
                    <DialogHeader
                        title={title(request)}
                        subtitle={subtitle(kind, isPlaceholder)}
                        onOpenChange={(isOpen) => !isOpen && onClose()}
                    />
                }
                content={
                    <LayoutContent>
                        <VStack gap={4}>
                            <SegmentedControl
                                label="Kind"
                                value={kind}
                                onChange={(next) => setKind(next as SecretKind)}
                                layout="fill"
                            >
                                <SegmentedControlItem
                                    value="secret"
                                    label="Secret · masked"
                                    icon={<Icon icon={LockClosedIcon} />}
                                />
                                <SegmentedControlItem
                                    value="variable"
                                    label="Variable · plain"
                                    icon={<Icon icon={VariableIcon} />}
                                />
                            </SegmentedControl>
                            <TextInput
                                label="Label"
                                value={label}
                                onChange={setLabel}
                                placeholder={kind === 'secret' ? 'Password' : 'Username'}
                                status={status('label')}
                                statusVariant="detached"
                                hasAutoFocus={label === ''}
                                autoComplete="off"
                                size="lg"
                            />
                            {!isPlaceholder && (
                                <VStack gap={2}>
                                    <TextArea
                                        label="Value"
                                        description={
                                            needsValue || request.value !== undefined
                                                ? undefined
                                                : 'Leave empty to keep the current value.'
                                        }
                                        value={value}
                                        onChange={setValue}
                                        rows={kind === 'secret' ? 3 : 1}
                                        hasSpellCheck={false}
                                        hasAutoFocus={label !== ''}
                                        autoComplete="off"
                                        status={status('value')}
                                        statusVariant="detached"
                                        width="100%"
                                    />
                                    {kind === 'secret' && <Generator onGenerate={setValue} />}
                                </VStack>
                            )}
                        </VStack>
                    </LayoutContent>
                }
                footer={
                    <LayoutFooter>
                        <VStack gap={3}>
                            {!isNew && !isPlaceholder && (
                                <Text type="supporting">
                                    A new value takes effect as soon as you update it. The current one stays under
                                    Earlier values, and the page's history shows the change from the next saved version.
                                </Text>
                            )}
                            <HStack gap={2} hAlign="end">
                                <Button label="Cancel" variant="secondary" onClick={onClose} />
                                <Button
                                    type="submit"
                                    variant="primary"
                                    label={submitLabel(request, kind)}
                                    isLoading={isSaving}
                                />
                            </HStack>
                        </VStack>
                    </LayoutFooter>
                }
            />
        </form>
    );
}

function title({ mode, kind, label, isPlaceholder }: SecretRequest): string {
    if (isPlaceholder) {
        return label === '' ? 'Add a placeholder' : 'Edit placeholder';
    }

    if (mode === 'edit') {
        return `Edit ${kind}`;
    }

    return label === '' ? `Add a ${kind}` : `Set ${label}`;
}

function subtitle(kind: SecretKind, isPlaceholder: boolean): string {
    if (isPlaceholder) {
        return 'Each page made from this template asks for its own value. Templates never hold values.';
    }

    return kind === 'secret'
        ? 'For passwords, keys and tokens. Stored encrypted and masked, and every reveal is written to the audit log.'
        : 'For what isn’t sensitive, such as a URL or username. Anyone who can read the page sees it.';
}

function submitLabel({ mode, label, isPlaceholder }: SecretRequest, kind: SecretKind): string {
    if (isPlaceholder) {
        return label === '' ? 'Add placeholder' : 'Save placeholder';
    }

    return `${mode === 'create' ? 'Add' : 'Update'} ${kind}`;
}

function fieldOf(error: RequestError): 'label' | 'value' | null {
    const errors = error.body.errors as Record<string, unknown> | undefined;

    if (errors?.label) {
        return 'label';
    }

    return errors?.value ? 'value' : null;
}

interface GeneratorOptions {
    length: number;
    hasSymbols: boolean;
    hasNumbers: boolean;
    /** Leaves out characters that are easy to misread, such as O and 0, l and 1. */
    avoidsLookAlikes: boolean;
}

const LENGTHS = [16, 20, 24, 32, 48, 64];

/** The Generate button with what the password should hold. */
function Generator({ onGenerate }: { onGenerate: (password: string) => void }) {
    const [options, setOptions] = useState<GeneratorOptions>({
        length: 24,
        hasSymbols: true,
        hasNumbers: true,
        avoidsLookAlikes: true,
    });
    const change = (changes: Partial<GeneratorOptions>) => setOptions((current) => ({ ...current, ...changes }));

    return (
        <HStack gap={3} vAlign="center" wrap="wrap">
            <Button
                label="Generate"
                icon={<Icon icon={SparklesIcon} />}
                variant="secondary"
                size="sm"
                onClick={() => onGenerate(generatePassword(options))}
            />
            <Selector
                label="Length"
                size="sm"
                variant="ghost"
                options={LENGTHS.map((length) => ({ value: String(length), label: `Length ${length}` }))}
                value={String(options.length)}
                onChange={(length) => length && change({ length: Number(length) })}
                isLabelHidden
            />
            <CheckboxInput
                label="Symbols"
                value={options.hasSymbols}
                onChange={(hasSymbols) => change({ hasSymbols })}
            />
            <CheckboxInput
                label="Numbers"
                value={options.hasNumbers}
                onChange={(hasNumbers) => change({ hasNumbers })}
            />
            <CheckboxInput
                label="Avoid look-alikes"
                value={options.avoidsLookAlikes}
                onChange={(avoidsLookAlikes) => change({ avoidsLookAlikes })}
            />
        </HStack>
    );
}

const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz';
const DIGITS = '0123456789';
const SYMBOLS = '-_.!@#%^*+=';
const LOOK_ALIKES = /[IlO01]/g;

/** A password from the browser's secure random source. */
export function generatePassword({
    length = 24,
    hasSymbols = true,
    hasNumbers = true,
    avoidsLookAlikes = true,
}: Partial<GeneratorOptions> = {}): string {
    let alphabet = LETTERS + (hasNumbers ? DIGITS : '') + (hasSymbols ? SYMBOLS : '');

    if (avoidsLookAlikes) {
        alphabet = alphabet.replace(LOOK_ALIKES, '');
    }

    const limit = 256 - (256 % alphabet.length);
    let password = '';

    while (password.length < length) {
        for (const byte of crypto.getRandomValues(new Uint8Array(length * 2))) {
            // Bytes past the last full run of the alphabet would favour its first characters.
            if (byte < limit && password.length < length) {
                password += alphabet[byte % alphabet.length];
            }
        }
    }

    return password;
}
