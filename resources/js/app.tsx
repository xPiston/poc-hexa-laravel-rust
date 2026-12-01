import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        // Le bleu primaire du theme, pour que la barre de progression des
        // navigations Inertia ne jure pas avec le reste.
        color: 'hsl(221 83% 53%)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
