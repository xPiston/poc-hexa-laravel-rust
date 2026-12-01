import { clsx, type ClassValue } from 'clsx';
import { parseISO } from 'date-fns';
import { twMerge } from 'tailwind-merge';

/** Fusionne des classes Tailwind (pattern shadcn/ui). */
export function cn(...inputs: ClassValue[]): string {
    return twMerge(clsx(inputs));
}

/**
 * Lit un instant UTC pour l'afficher tel quel.
 *
 * Le serveur envoie des instants RFC 3339 (`2026-12-02T09:00:00Z`) et toute
 * l'application travaille en UTC, y compris la grille du planning. Un
 * `parseISO` nu les ramènerait au fuseau du navigateur : un créneau de 9 h
 * s'afficherait à 10 h à Paris, et la même réservation serait à deux heures
 * différentes selon la page. On enlève donc le `Z` pour lire l'heure écrite,
 * et pas le moment auquel elle correspond.
 *
 * À ne pas utiliser pour comparer deux dates : là, c'est bien le moment qui
 * compte (voir le calcul de la pénalité dans `pages/Bookings.tsx`).
 */
export function readUtc(instant: string): Date {
    return parseISO(instant.replace(/Z$/, ''));
}
