import { Button } from '@astryxdesign/core/Button';
import { Icon } from '@astryxdesign/core/Icon';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { PlusIcon } from '@heroicons/react/24/outline';
import { useState } from 'react';

import FormDialog from '../../components/FormDialog';
import TextField from '../../components/TextField';
import AppLayout, { PageHeading } from '../../layouts/AppLayout';

interface Template {
    id: string;
    name: string;
    description: string | null;
    created_by: string | null;
    can_update: boolean;
    /** How many secrets and variables a page made from it asks for. */
    placeholders: number;
}

export default function Index({ templates }: { templates: Template[] }) {
    const [isCreating, setIsCreating] = useState(false);

    return (
        <AppLayout
            title="Templates"
            actions={
                <Button
                    label="New template"
                    variant="primary"
                    icon={<Icon icon={PlusIcon} />}
                    onClick={() => setIsCreating(true)}
                />
            }
        >
            <PageHeading
                title="Templates"
                description="Starting points for new pages. Secrets in a template are placeholders: whoever creates the page fills in the values."
            />
            <VStack gap={6}>
                <List hasDividers edge="flush">
                    {templates.length > 0 ? (
                        templates.map((template) => (
                            <ListItem
                                key={template.id}
                                label={template.name}
                                align="first-line"
                                description={<Text type="supporting">{template.description ?? 'No description'}</Text>}
                                endContent={
                                    <Text type="supporting">
                                        {[
                                            template.created_by,
                                            template.placeholders > 0 &&
                                                `${template.placeholders} ${template.placeholders === 1 ? 'placeholder' : 'placeholders'}`,
                                        ]
                                            .filter(Boolean)
                                            .join(' · ')}
                                    </Text>
                                }
                                href={`/templates/${template.id}`}
                            />
                        ))
                    ) : (
                        <ListItem
                            label="No templates yet"
                            description={
                                <Text type="supporting">
                                    Write one from scratch, or save a page you like as a template.
                                </Text>
                            }
                        />
                    )}
                </List>
            </VStack>
            <FormDialog
                isOpen={isCreating}
                onOpenChange={setIsCreating}
                title="New template"
                subtitle="It opens in the editor, where you write it like a page."
                action="/templates"
                errorBag="template"
                submitLabel="Create template"
            >
                {(errors) => (
                    <VStack gap={4}>
                        <TextField name="name" label="Name" error={errors.name} hasAutoFocus />
                        <TextField
                            name="description"
                            label="Description"
                            description="When should someone use it?"
                            isOptional
                            error={errors.description}
                        />
                    </VStack>
                )}
            </FormDialog>
        </AppLayout>
    );
}
