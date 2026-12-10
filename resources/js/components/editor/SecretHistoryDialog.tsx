import { Button } from '@astryxdesign/core/Button';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Layout, LayoutContent, LayoutFooter } from '@astryxdesign/core/Layout';
import { Link } from '@astryxdesign/core/Link';
import { List, ListItem } from '@astryxdesign/core/List';
import { Spinner } from '@astryxdesign/core/Spinner';
import { Text } from '@astryxdesign/core/Text';
import { useToast } from '@astryxdesign/core/Toast';
import { Token } from '@astryxdesign/core/Token';
import { CheckIcon } from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import { Fragment, useEffect, useState } from 'react';

import { momentOf } from '../../lib';
import { send } from './api';
import { CLIPBOARD_FOR_S, useReveal } from './reveal';
import type { ShownSecret } from './SecretsContext';

interface Version {
    id: string;
    created_at: string;
    created_by: string | null;
    is_current: boolean;
    /** A variable's value. A secret's is revealed one version at a time, and each reveal is audited. */
    value: string | null;
    /** The page versions saved with this value. */
    revisions: { id: string; number: number }[];
}

interface Answer {
    page: { id: string; title: string };
    versions: Version[];
}

interface Props {
    secret: ShownSecret | null;
    canUpdate: boolean;
    onClose: () => void;
    onRestored: (secret: ShownSecret) => void;
}

/** Every value a secret or variable has held, the page versions that used it, and a way to put one back. */
export default function SecretHistoryDialog({ secret, canUpdate, onClose, onRestored }: Props) {
    const showToast = useToast();
    const [answer, setAnswer] = useState<Answer | null>(null);
    const [busy, setBusy] = useState<string | null>(null);

    useEffect(() => {
        setAnswer(null);

        if (secret === null) {
            return;
        }

        send<Answer>('get', `/secrets/${secret.id}/versions`)
            .then(setAnswer)
            .catch((error: Error) => showToast({ body: error.message, type: 'error' }));
    }, [secret, showToast]);

    const restore = async (version: Version) => {
        if (secret === null) {
            return;
        }

        setBusy(version.id);

        try {
            onRestored(await send<ShownSecret>('post', `/secret-versions/${version.id}/restores`));
            setAnswer(await send<Answer>('get', `/secrets/${secret.id}/versions`));
            showToast({ body: `Put back the value set ${momentOf(version.created_at)}.` });
        } catch (error) {
            showToast({ body: (error as Error).message, type: 'error' });
        } finally {
            setBusy(null);
        }
    };

    const close = (isOpen: boolean) => !isOpen && onClose();

    return (
        <Dialog isOpen={secret !== null} onOpenChange={close} width={640}>
            {secret && (
                <Layout
                    height="auto"
                    header={
                        <DialogHeader
                            title={`Earlier values of ${secret.label}`}
                            subtitle={
                                answer
                                    ? `${answer.versions.length} ${answer.versions.length === 1 ? 'value' : 'values'} in ${answer.page.title}.${secret.kind === 'secret' ? ' Reveals are logged and hide again after 30 seconds.' : ''}`
                                    : undefined
                            }
                            onOpenChange={close}
                        />
                    }
                    content={
                        <LayoutContent>
                            {answer === null ? (
                                <HStack hAlign="center">
                                    <Spinner />
                                </HStack>
                            ) : (
                                <List hasDividers edge="flush">
                                    {answer.versions.map((version) => (
                                        <ValueRow
                                            key={version.id}
                                            secret={secret}
                                            version={version}
                                            // A variable's masked values were set while it was a secret, and putting one
                                            // back would show it to every reader without a reveal.
                                            canRestore={
                                                canUpdate &&
                                                !version.is_current &&
                                                !(secret.kind === 'variable' && version.value === null)
                                            }
                                            isBusy={busy !== null}
                                            onRestore={() => restore(version)}
                                        />
                                    ))}
                                </List>
                            )}
                        </LayoutContent>
                    }
                    footer={
                        <LayoutFooter>
                            <HStack gap={4} hAlign="between" vAlign="center">
                                <Text type="supporting">
                                    {canUpdate
                                        ? 'Using an old value saves it as the current one. The value it replaces stays here.'
                                        : 'Every value is kept with the page’s history.'}
                                </Text>
                                {answer && (
                                    <Button
                                        label="Open page history"
                                        variant="secondary"
                                        onClick={() =>
                                            router.visit(`/pages/${answer.page.id}/revisions?secret=${secret.id}`)
                                        }
                                    />
                                )}
                            </HStack>
                        </LayoutFooter>
                    }
                />
            )}
        </Dialog>
    );
}

function ValueRow({
    secret,
    version,
    canRestore,
    isBusy,
    onRestore,
}: {
    secret: ShownSecret;
    version: Version;
    canRestore: boolean;
    isBusy: boolean;
    onRestore: () => void;
}) {
    const shown = useReveal(async () =>
        version.value !== null
            ? version.value
            : (await send<{ value: string }>('post', `/secret-versions/${version.id}/reveals`)).value,
    );
    const value = version.value ?? shown.value;

    return (
        <ListItem
            label={
                value === null ? (
                    <Text type="code" color="secondary">
                        ••••••••••••••••
                    </Text>
                ) : (
                    <Text type="code" wordBreak="break-all">
                        {value}
                    </Text>
                )
            }
            description={
                <HStack gap={2} vAlign="center" wrap="wrap">
                    <Text type="supporting">
                        Set {momentOf(version.created_at)}
                        {version.created_by && ` by ${version.created_by}`}
                    </Text>
                    <Text type="supporting">·</Text>
                    <UsedIn secret={secret} revisions={version.revisions} />
                </HStack>
            }
            endContent={
                <HStack gap={1} vAlign="center">
                    {version.is_current && <Token label="Current" size="sm" />}
                    {shown.value !== null && <Text type="supporting">Hides in {shown.hidesIn} s</Text>}
                    {version.value === null && (
                        <Button
                            label={
                                shown.value !== null
                                    ? 'Hide'
                                    : shown.blockedFor > 0
                                      ? `Reveal in ${shown.blockedFor} s`
                                      : 'Reveal'
                            }
                            variant="secondary"
                            size="sm"
                            isLoading={shown.isRevealing}
                            isDisabled={shown.blockedFor > 0 && shown.value === null}
                            onClick={() => void shown.toggle()}
                        />
                    )}
                    {shown.isCopied ? (
                        <HStack gap={1} vAlign="center">
                            <Icon icon={CheckIcon} size="sm" color="secondary" />
                            <Text type="supporting">
                                {version.value === null ? `Copied · clears in ${CLIPBOARD_FOR_S} s` : 'Copied'}
                            </Text>
                        </HStack>
                    ) : (
                        <Button label="Copy" variant="ghost" size="sm" onClick={() => void shown.copy()} />
                    )}
                    {canRestore && (
                        <Button
                            label="Use this value"
                            variant="ghost"
                            size="sm"
                            isDisabled={isBusy}
                            onClick={onRestore}
                        />
                    )}
                </HStack>
            }
        />
    );
}

/** “In use in versions 6 to 13”, each run of versions linking to the first of them in the page's history. */
function UsedIn({ secret, revisions }: { secret: ShownSecret; revisions: Version['revisions'] }) {
    if (revisions.length === 0) {
        return <Text type="supporting">Not in a saved version yet</Text>;
    }

    const runs: Version['revisions'][] = [];

    for (const revision of [...revisions].sort((a, b) => a.number - b.number)) {
        const run = runs.at(-1);

        if (run && run[run.length - 1].number === revision.number - 1) {
            run.push(revision);
        } else {
            runs.push([revision]);
        }
    }

    const describe = (run: Version['revisions']) =>
        run.length === 1
            ? `version ${run[0].number}`
            : run.length === 2
              ? `versions ${run[0].number} and ${run[1].number}`
              : `versions ${run[0].number} to ${run[run.length - 1].number}`;

    return (
        <Text type="supporting">
            In use in{' '}
            {runs.map((run, index) => (
                <Fragment key={run[0].id}>
                    {index > 0 && ', '}
                    <Link href={`/revisions/${run[run.length - 1].id}?secret=${secret.id}`} type="supporting">
                        {describe(run)}
                    </Link>
                </Fragment>
            ))}
        </Text>
    );
}
