import { cn } from '@/lib/utils';
import type { BookingStatus } from '@/types';

/**
 * Le badge applicatif : il mappe le statut métier d'une réservation sur une
 * couleur. Les six statuts sont ceux de la machine à états du domaine
 * (`crates/booking-domain/src/status.rs`), et le compilateur TypeScript
 * refuse d'en oublier un, comme le compilateur Rust refuse d'oublier une
 * transition.
 */
const STATUS_STYLES: Record<BookingStatus, string> = {
    EN_ATTENTE: 'bg-warning/15 text-warning border-warning/30',
    CONFIRMEE: 'bg-success/15 text-success border-success/30',
    TERMINEE: 'bg-muted text-muted-foreground border-border',
    ANNULEE: 'bg-muted text-muted-foreground border-border',
    ANNULEE_AVEC_PENALITE: 'bg-destructive/15 text-destructive border-destructive/30',
    EXPIREE: 'bg-muted text-muted-foreground border-border line-through',
};

const STATUS_LABELS: Record<BookingStatus, string> = {
    EN_ATTENTE: 'En attente',
    CONFIRMEE: 'Confirmée',
    TERMINEE: 'Terminée',
    ANNULEE: 'Annulée',
    ANNULEE_AVEC_PENALITE: 'Annulée (pénalité)',
    EXPIREE: 'Expirée',
};

export function StatusBadge({ status, waitlisted }: { status: BookingStatus; waitlisted?: boolean }) {
    const label = waitlisted && status === 'EN_ATTENTE' ? "Liste d'attente" : STATUS_LABELS[status];

    return (
        <span
            className={cn(
                'inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-medium',
                STATUS_STYLES[status],
            )}
        >
            {label}
        </span>
    );
}
