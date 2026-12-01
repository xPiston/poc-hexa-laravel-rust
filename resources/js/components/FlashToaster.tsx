import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { Toaster, toast } from 'sonner';

interface FlashToast {
    level: 'success' | 'error' | 'warning' | 'info';
    message: string;
}

/**
 * Affiche les messages flashés par les handlers (`src/http/toasts.rs`).
 *
 * Ils arrivent dans le champ `flash` de la page et non dans ses props : le
 * bouton « retour » du navigateur ne les fait donc pas réapparaître.
 */
export function FlashToaster({ theme }: { theme: 'light' | 'dark' }) {
    const { flash } = usePage();

    useEffect(() => {
        const messages = Array.isArray(flash.toasts) ? (flash.toasts as FlashToast[]) : [];

        for (const { level, message } of messages) {
            toast[level](message);
        }
    }, [flash]);

    return <Toaster theme={theme} richColors position="top-right" />;
}
