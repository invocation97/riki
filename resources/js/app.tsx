import '../css/app.css';
import { LayerProvider } from '@astryxdesign/core/Layer';
import { LinkProvider } from '@astryxdesign/core/Link';
import { createInertiaApp, Link, router } from '@inertiajs/react';

import { ThemedApp } from './colorMode';
import { ShellProvider } from './commands';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'var(--color-text-primary)',
    },
    withApp: (app) => (
        <ThemedApp>
            <LayerProvider toast={{ position: 'bottomEnd' }}>
                <LinkProvider component={Link}>
                    <ShellProvider>{app}</ShellProvider>
                </LinkProvider>
            </LayerProvider>
        </ThemedApp>
    ),
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });

    // In development StyleX serves its CSS from the Vite server, but the page comes from the Rust server,
    // so the plugin's own relative stylesheet link can't reach it.
    const stylesheet = document.createElement('link');
    const url = new URL(/* @vite-ignore */ '/virtual:stylex.css', import.meta.url);
    const refresh = () => {
        url.searchParams.set('t', String(Date.now()));
        stylesheet.href = url.href;
    };

    stylesheet.rel = 'stylesheet';
    refresh();
    document.head.append(stylesheet);
    import.meta.hot?.on('stylex:css-update', refresh);
}
