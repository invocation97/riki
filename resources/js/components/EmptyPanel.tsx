import { Card } from '@astryxdesign/core/Card';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Icon, type IconType } from '@astryxdesign/core/Icon';
import { borderVars, colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import * as stylex from '@stylexjs/stylex';
import type { ReactNode } from 'react';

const styles = stylex.create({
    panel: {
        borderColor: colorVars['--color-border-emphasized'],
        borderStyle: 'dashed',
        borderWidth: borderVars['--border-width'],
        paddingBlock: spacingVars['--spacing-10'],
    },
});

/** Where a list would be: a dashed outline saying what will appear there. */
export default function EmptyPanel({
    icon,
    title,
    description,
    actions,
}: {
    icon: IconType;
    title: string;
    description: string;
    actions?: ReactNode;
}) {
    return (
        <Card variant="transparent" padding={6} width="100%" xstyle={styles.panel}>
            <EmptyState
                icon={<Icon icon={icon} size="lg" color="secondary" />}
                title={title}
                description={description}
                actions={actions}
            />
        </Card>
    );
}
