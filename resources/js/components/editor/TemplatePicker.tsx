import { Button } from '@astryxdesign/core/Button';
import { ClickableCard } from '@astryxdesign/core/ClickableCard';
import { Dialog, DialogHeader } from '@astryxdesign/core/Dialog';
import { Grid } from '@astryxdesign/core/Grid';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { Layout, LayoutContent } from '@astryxdesign/core/Layout';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { DocumentDuplicateIcon } from '@heroicons/react/24/outline';

export interface PageTemplate {
    key: string;
    name: string;
    description: string | null;
    body: string;
}

interface Props {
    templates: PageTemplate[];
    onPick: (template: PageTemplate) => void;
}

/** Shown under an empty page, so a new page can start from structure instead of a blank screen. */
export function TemplateSuggestions({ templates, onPick }: Props) {
    if (templates.length === 0) {
        return null;
    }

    return (
        <VStack gap={3}>
            <HStack gap={2} hAlign="between" vAlign="center">
                <VStack gap={0.5}>
                    <Text type="label">Start from a template</Text>
                    <Text type="supporting">
                        Or just start typing. Type / for secrets, checklists, tables and more.
                    </Text>
                </VStack>
                <Button label="Manage templates" variant="ghost" size="sm" href="/templates" />
            </HStack>
            <Grid columns={{ minWidth: 220 }} gap={3}>
                {templates.map((template) => (
                    <ClickableCard
                        key={template.key}
                        label={`Start from ${template.name}`}
                        onClick={() => onPick(template)}
                        padding={3}
                    >
                        <VStack gap={1}>
                            <HStack gap={2} vAlign="center">
                                <Icon icon={DocumentDuplicateIcon} size="sm" color="secondary" />
                                <Text type="label">{template.name}</Text>
                            </HStack>
                            {template.description && (
                                <Text type="supporting" maxLines={2}>
                                    {template.description}
                                </Text>
                            )}
                        </VStack>
                    </ClickableCard>
                ))}
            </Grid>
        </VStack>
    );
}

/** The picker the `/template` command opens, to drop a template in where the caret is. */
export function TemplateDialog({
    templates,
    onPick,
    isOpen,
    onClose,
}: Props & { isOpen: boolean; onClose: () => void }) {
    return (
        <Dialog isOpen={isOpen} onOpenChange={(open) => !open && onClose()} width={520}>
            <Layout
                header={
                    <DialogHeader
                        title="Insert a template"
                        subtitle="Its secrets arrive empty, ready for this page's own values."
                        onOpenChange={(open) => !open && onClose()}
                    />
                }
                content={
                    <LayoutContent>
                        <List hasDividers edge="flush">
                            {templates.map((template) => (
                                <ListItem
                                    key={template.key}
                                    label={template.name}
                                    description={template.description ?? undefined}
                                    startContent={<Icon icon={DocumentDuplicateIcon} color="secondary" />}
                                    onClick={() => onPick(template)}
                                />
                            ))}
                        </List>
                    </LayoutContent>
                }
            />
        </Dialog>
    );
}
