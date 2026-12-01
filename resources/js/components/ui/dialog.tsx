import { useEffect, type HTMLAttributes, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

import { cn } from '@/lib/utils';

type DivProps = HTMLAttributes<HTMLDivElement>;

/**
 * Une boîte de dialogue modale.
 *
 * La version React/REST du POC prenait `@radix-ui/react-dialog` ; ici elle est
 * écrite à la main, parce qu'elle n'a besoin que de trois choses : un fond qui
 * ferme au clic, la touche Échap, et le même habillage que la carte. Les
 * classes sont identiques, donc le rendu l'est aussi.
 */
export function Dialog({ open, onClose, children }: { open: boolean; onClose: () => void; children: ReactNode }) {
    useEffect(() => {
        if (!open) {
            return;
        }

        const close = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                onClose();
            }
        };

        document.addEventListener('keydown', close);

        return () => document.removeEventListener('keydown', close);
    }, [open, onClose]);

    if (!open || typeof document === 'undefined') {
        return null;
    }

    return createPortal(
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
            <button
                type="button"
                aria-label="Fermer"
                onClick={onClose}
                className="animate-overlay-in absolute inset-0 cursor-default bg-black/60"
            />
            <div
                role="dialog"
                aria-modal="true"
                className="animate-panel-in relative z-10 w-full max-w-lg space-y-4 rounded-lg border bg-background p-6 shadow-lg"
            >
                {children}
            </div>
        </div>,
        document.body,
    );
}

export function DialogHeader({ className, ...props }: DivProps) {
    return <div className={cn('flex flex-col space-y-1.5', className)} {...props} />;
}

export function DialogTitle({ className, ...props }: DivProps) {
    return <div className={cn('text-lg leading-none font-semibold tracking-tight', className)} {...props} />;
}

export function DialogDescription({ className, ...props }: DivProps) {
    return <div className={cn('text-sm text-muted-foreground', className)} {...props} />;
}

export function DialogFooter({ className, ...props }: DivProps) {
    return <div className={cn('flex flex-col-reverse gap-2 sm:flex-row sm:justify-end', className)} {...props} />;
}
