import { Badge } from '@astryxdesign/core/Badge';
import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { DropdownMenu, type DropdownMenuOption } from '@astryxdesign/core/DropdownMenu';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Kbd } from '@astryxdesign/core/Kbd';
import { Link } from '@astryxdesign/core/Link';
import { MoreMenu } from '@astryxdesign/core/MoreMenu';
import { Text } from '@astryxdesign/core/Text';
import { useToast } from '@astryxdesign/core/Toast';
import { VStack } from '@astryxdesign/core/VStack';
import { borderVars, colorVars, focusVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import {
    CheckIcon,
    ClipboardDocumentIcon,
    EllipsisHorizontalIcon,
    EyeIcon,
    EyeSlashIcon,
    KeyIcon,
    LockClosedIcon,
    NoSymbolIcon,
    VariableIcon,
} from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { send } from './api';
import { CLIPBOARD_FOR_S, useReveal } from './reveal';
import { type SecretData, secretSource } from './secretSyntax';
import { type ShownSecret, useSecrets } from './SecretsContext';

const styles = stylex.create({
    block: {
        outline: 'none',
        ':focus-visible': {
            outlineColor: focusVars['--focus-outline-color'],
            outlineStyle: focusVars['--focus-outline-style'],
            outlineWidth: focusVars['--focus-outline-width'],
            outlineOffset: focusVars['--focus-outline-offset'],
        },
    },
    // A secret sits on a muted fill behind a solid hairline; a variable has no fill and a dashed border, so
    // the two read apart even without colour.
    secret: {
        borderColor: colorVars['--color-border'],
        borderStyle: 'solid',
        borderWidth: borderVars['--border-width'],
    },
    variable: {
        borderColor: colorVars['--color-border-emphasized'],
        borderStyle: 'dashed',
        borderWidth: borderVars['--border-width'],
    },
    details: {
        flexGrow: 1,
        minWidth: 0,
    },
    value: {
        whiteSpace: 'pre-wrap',
    },
    warning: {
        backgroundColor: colorVars['--color-warning-muted'],
        color: colorVars['--color-on-warning-muted'],
        paddingBlock: spacingVars['--spacing-2'],
        paddingInline: spacingVars['--spacing-3'],
        borderRadius: spacingVars['--spacing-2'],
    },
});

export default function SecretBlock({ data }: { data: SecretData }) {
    const { secrets } = useSecrets();

    if (!('id' in data)) {
        return <Placeholder label={data.label} kind={data.kind ?? 'secret'} />;
    }

    const secret = secrets.get(data.id);

    if (!secret) {
        return <MissingSecret />;
    }

    return secret.kind === 'variable' ? <StoredVariable secret={secret} /> : <StoredSecret secret={secret} />;
}

/** Text that still points at a secret this page no longer has, such as one deleted before the text was saved. */
function MissingSecret() {
    const { canUpdate, removeBlock } = useSecrets();
    const ref = useRef<HTMLElement>(null);

    return (
        <Card variant="muted" padding={3} width="100%">
            <HStack ref={ref} gap={3} vAlign="center">
                <Icon icon={NoSymbolIcon} color="secondary" />
                <VStack gap={0.5} xstyle={styles.details}>
                    <Text type="label">Deleted secret</Text>
                    <Text type="supporting">
                        It was taken off this page. Remove this line, or restore an earlier version from the history.
                    </Text>
                </VStack>
                {canUpdate && (
                    <Button
                        label="Remove"
                        variant="ghost"
                        size="sm"
                        onClick={() => ref.current && removeBlock(ref.current)}
                    />
                )}
            </HStack>
        </Card>
    );
}

function StoredSecret({ secret }: { secret: ShownSecret }) {
    const { revealUrl } = useSecrets();
    const url = revealUrl(secret.id);
    const shown = useReveal(async () => (await send<{ value: string }>('post', url ?? '')).value);
    const reveal = () => void shown.toggle();

    return (
        <Block
            secret={secret}
            icon={LockClosedIcon}
            onReveal={url === null ? undefined : reveal}
            onCopy={url === null ? undefined : shown.copy}
            value={
                shown.value === null ? (
                    shown.isRevealing ? (
                        <Text type="supporting">Revealing…</Text>
                    ) : (
                        <Text type="code" color="secondary">
                            {url === null ? 'No value saved at this point' : '••••••••••••••••'}
                        </Text>
                    )
                ) : (
                    <Text type="code" display="block" wordBreak="break-all" xstyle={styles.value}>
                        {shown.value}
                    </Text>
                )
            }
            status={
                shown.isCopied ? (
                    <Copied note={`clears in ${CLIPBOARD_FOR_S} s`} />
                ) : (
                    shown.value !== null && <Text type="supporting">Hides in {shown.hidesIn} s · reveal logged</Text>
                )
            }
            actions={
                url !== null && (
                    <>
                        <Button
                            label={
                                shown.value !== null
                                    ? 'Hide'
                                    : shown.blockedFor > 0
                                      ? `Reveal in ${shown.blockedFor} s`
                                      : 'Reveal'
                            }
                            tooltip={shown.value === null ? 'Reveal (R)' : 'Hide (R)'}
                            icon={<Icon icon={shown.value === null ? EyeIcon : EyeSlashIcon} />}
                            variant="secondary"
                            size="sm"
                            isLoading={shown.isRevealing}
                            isDisabled={shown.blockedFor > 0 && shown.value === null}
                            onClick={reveal}
                        />
                        {!shown.isCopied && <CopyButton label={secret.label} onCopy={shown.copy} />}
                    </>
                )
            }
            footer={
                shown.isRefused && (
                    <Text xstyle={styles.warning}>
                        You’ve revealed 60 secrets in the last minute. Reveals unlock again in {shown.blockedFor}{' '}
                        seconds.
                    </Text>
                )
            }
        />
    );
}

/** Not sensitive, so its value is on show and copied without a reveal. */
function StoredVariable({ secret }: { secret: ShownSecret }) {
    const showToast = useToast();
    const [isCopied, setIsCopied] = useState(false);
    const value = secret.value ?? '';

    useEffect(() => {
        if (!isCopied) {
            return;
        }

        const timer = setTimeout(() => setIsCopied(false), 4_000);

        return () => clearTimeout(timer);
    }, [isCopied]);

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(value);
            setIsCopied(true);
        } catch (error) {
            showToast({ body: (error as Error).message, type: 'error' });
        }
    };

    return (
        <Block
            secret={secret}
            icon={VariableIcon}
            onCopy={copy}
            value={
                isWebAddress(value) ? (
                    <Link href={value} isExternalLink type="code">
                        {value}
                    </Link>
                ) : (
                    <Text type="code" display="block" wordBreak="break-all" xstyle={styles.value}>
                        {value}
                    </Text>
                )
            }
            status={isCopied && <Copied />}
            actions={!isCopied && <CopyButton label={secret.label} onCopy={copy} />}
        />
    );
}

/**
 * The frame both kinds share. Focused from the keyboard, R reveals, C copies, E edits, ⌫ deletes and ↵ opens
 * the menu. The keys are caught on the block itself, before the editor around it can treat them as typing.
 */
function Block({
    secret,
    icon,
    value,
    status,
    actions,
    footer,
    onReveal,
    onCopy,
}: {
    secret: ShownSecret;
    icon: typeof LockClosedIcon;
    value: ReactNode;
    status?: ReactNode;
    actions?: ReactNode;
    footer?: ReactNode;
    onReveal?: () => void;
    onCopy?: () => void;
}) {
    const { canUpdate, edit, remove, showHistory, valueCount, pageHistoryUrl } = useSecrets();
    const ref = useRef<HTMLDivElement>(null);
    const [isMenuOpen, setIsMenuOpen] = useState(false);
    const [isKeyboardFocused, setIsKeyboardFocused] = useState(false);
    const noun = secret.kind === 'variable' ? 'variable' : 'secret';
    const count = valueCount?.(secret.id);

    const keys = useRef<Record<string, (() => void) | undefined>>({});
    keys.current = {
        r: onReveal,
        c: onCopy,
        e: canUpdate ? () => edit(secret.id) : undefined,
        backspace: canUpdate ? () => remove(secret.id) : undefined,
        delete: canUpdate ? () => remove(secret.id) : undefined,
        enter: () => setIsMenuOpen(true),
    };

    useEffect(() => {
        const element = ref.current;

        if (!element) {
            return;
        }

        const onKeyDown = (event: KeyboardEvent) => {
            if (event.target !== element || event.metaKey || event.ctrlKey || event.altKey) {
                return;
            }

            const run = keys.current[event.key.toLowerCase()];

            if (run) {
                event.preventDefault();
                event.stopPropagation();
                run();
            }
        };

        element.addEventListener('keydown', onKeyDown);

        return () => element.removeEventListener('keydown', onKeyDown);
    }, []);

    const items: DropdownMenuOption[] = [
        ...(canUpdate
            ? [{ label: `Edit ${noun}…`, endContent: <Kbd keys="e" />, onClick: () => edit(secret.id) }]
            : []),
        ...(showHistory
            ? [
                  {
                      label: 'Earlier values',
                      endContent: count !== undefined ? <Badge label={count} /> : undefined,
                      onClick: () => showHistory(secret.id),
                  },
              ]
            : []),
        ...(pageHistoryUrl
            ? [{ label: 'Show in page history', onClick: () => router.visit(pageHistoryUrl(secret.id)) }]
            : []),
        ...(canUpdate
            ? [
                  { type: 'divider' as const },
                  {
                      label: `Delete ${noun}…`,
                      variant: 'destructive' as const,
                      endContent: <Kbd keys="backspace" />,
                      onClick: () => remove(secret.id),
                  },
              ]
            : []),
    ];

    return (
        <Card
            ref={ref}
            tabIndex={0}
            role="group"
            aria-label={`${secret.label}, ${noun}`}
            variant={secret.kind === 'variable' ? 'transparent' : 'muted'}
            padding={3}
            width="100%"
            xstyle={[styles.block, secret.kind === 'variable' ? styles.variable : styles.secret]}
            onFocus={(event) =>
                setIsKeyboardFocused(event.target === ref.current && ref.current.matches(':focus-visible'))
            }
            onBlur={() => setIsKeyboardFocused(false)}
        >
            <VStack gap={2}>
                <HStack gap={3} vAlign="center">
                    <Icon icon={icon} color="secondary" />
                    <VStack gap={0.5} xstyle={styles.details}>
                        <HStack gap={1} vAlign="center">
                            <Text type="label">{secret.label}</Text>
                            <Text type="supporting">· {noun}</Text>
                        </HStack>
                        {value}
                    </VStack>
                    <HStack gap={2} vAlign="center">
                        {isKeyboardFocused ? (
                            <Text type="supporting">
                                {[onReveal && 'R reveal', onCopy && 'C copy', '↵ menu'].filter(Boolean).join(' · ')}
                            </Text>
                        ) : (
                            status
                        )}
                        {actions}
                        {items.length > 0 && (
                            <DropdownMenu
                                isMenuOpen={isMenuOpen}
                                onOpenChange={setIsMenuOpen}
                                hasChevron={false}
                                alignment="end"
                                menuWidth={240}
                                button={{
                                    label: `More for ${secret.label}`,
                                    tooltip: 'More',
                                    icon: <Icon icon={EllipsisHorizontalIcon} />,
                                    isIconOnly: true,
                                    variant: 'ghost',
                                    size: 'sm',
                                }}
                                items={items}
                            />
                        )}
                    </HStack>
                </HStack>
                {footer}
            </VStack>
        </Card>
    );
}

function Copied({ note }: { note?: string }) {
    return (
        <HStack gap={1} vAlign="center">
            <Icon icon={CheckIcon} size="sm" color="secondary" />
            <Text type="supporting">{note ? `Copied · ${note}` : 'Copied'}</Text>
        </HStack>
    );
}

function CopyButton({ label, onCopy }: { label: string; onCopy: () => void }) {
    return (
        <Button
            label="Copy"
            tooltip={`Copy ${label} (C)`}
            icon={<Icon icon={ClipboardDocumentIcon} />}
            variant="ghost"
            size="sm"
            onClick={onCopy}
        />
    );
}

/** A secret not given a value yet: a template's placeholder, or one a page made from a template still waits for. */
function Placeholder({ label, kind }: { label: string; kind: ShownSecret['kind'] }) {
    const { canUpdate, isTemplate, fill, removeBlock } = useSecrets();
    const ref = useRef<HTMLElement>(null);
    const noun = kind === 'variable' ? 'variable' : 'secret';

    return (
        <Card variant={kind === 'variable' ? 'transparent' : 'muted'} padding={3} width="100%" xstyle={styles.variable}>
            <HStack ref={ref} gap={3} vAlign="center">
                <Icon icon={kind === 'variable' ? VariableIcon : KeyIcon} color="secondary" />
                <VStack gap={0.5} xstyle={styles.details}>
                    <HStack gap={1} vAlign="center">
                        <Text type="label">{label}</Text>
                        <Text type="supporting">· {noun} placeholder</Text>
                    </HStack>
                    {isTemplate ? (
                        <Text type="code" color="secondary">
                            {secretSource({ label, kind })}
                        </Text>
                    ) : (
                        <Text type="supporting">No value yet</Text>
                    )}
                </VStack>
                {canUpdate &&
                    (isTemplate ? (
                        <MoreMenu
                            label={`More for ${label}`}
                            size="sm"
                            items={[
                                { label: 'Edit…', onClick: () => ref.current && fill(ref.current, label, kind) },
                                { type: 'divider' },
                                {
                                    label: 'Remove placeholder',
                                    variant: 'destructive',
                                    onClick: () => ref.current && removeBlock(ref.current),
                                },
                            ]}
                        />
                    ) : (
                        <Button
                            label="Set value"
                            size="sm"
                            onClick={() => ref.current && fill(ref.current, label, kind)}
                        />
                    ))}
            </HStack>
        </Card>
    );
}

function isWebAddress(value: string): boolean {
    return /^https?:\/\/\S+$/i.test(value.trim());
}
