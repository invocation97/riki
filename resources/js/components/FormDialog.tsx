import { Button } from '@astryxdesign/core/Button';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { HStack } from '@astryxdesign/core/HStack';
import { Layout, LayoutContent, LayoutFooter } from '@astryxdesign/core/Layout';
import { Form } from '@inertiajs/react';
import { type ComponentProps, type ReactNode, useState } from 'react';

type Errors = Record<string, string>;

interface Props {
    isOpen: boolean;
    onOpenChange: (isOpen: boolean) => void;
    title: string;
    subtitle?: string;
    action: string;
    method?: 'post' | 'put';
    submitLabel: string;
    /** The form's name on the server, when its errors are kept apart from the page's other forms. */
    errorBag?: string;
    transform?: ComponentProps<typeof Form>['transform'];
    children: (errors: Errors) => ReactNode;
}

/** A dialog holding one short form, which closes itself once the server accepts it. */
export default function FormDialog({
    isOpen,
    onOpenChange,
    title,
    subtitle,
    action,
    method = 'post',
    submitLabel,
    errorBag,
    transform,
    children,
}: Props) {
    // The fields keep their own state, so a new key is what empties them for the next time the dialog opens.
    const [attempt, setAttempt] = useState(0);

    const change = (next: boolean) => {
        if (!next) {
            setAttempt((count) => count + 1);
        }

        onOpenChange(next);
    };

    return (
        <Dialog isOpen={isOpen} onOpenChange={change} purpose="form" width={440}>
            <Form
                key={attempt}
                action={action}
                method={method}
                errorBag={errorBag}
                transform={transform}
                onSuccess={() => change(false)}
            >
                {({ errors, processing }) => (
                    <Layout
                        height="auto"
                        header={<DialogHeader title={title} subtitle={subtitle} onOpenChange={change} />}
                        content={<LayoutContent>{children(errors)}</LayoutContent>}
                        footer={
                            <LayoutFooter>
                                <HStack gap={2} hAlign="end">
                                    <Button label="Cancel" variant="secondary" onClick={() => change(false)} />
                                    <Button
                                        type="submit"
                                        variant="primary"
                                        label={submitLabel}
                                        isLoading={processing}
                                    />
                                </HStack>
                            </LayoutFooter>
                        }
                    />
                )}
            </Form>
        </Dialog>
    );
}
