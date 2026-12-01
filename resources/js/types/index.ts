/**
 * Les types envoyés par le serveur.
 *
 * Ce sont exactement les champs de `src/http/presenter.rs` : le domaine est en
 * Rust, mais l'interface ne voit que ces scalaires. Les noms sont les mêmes
 * que dans les versions Symfony, Quarkus et Go du POC.
 */

export type BookingStatus = 'EN_ATTENTE' | 'CONFIRMEE' | 'TERMINEE' | 'ANNULEE' | 'ANNULEE_AVEC_PENALITE' | 'EXPIREE';

export interface Resource {
    id: string;
    name: string;
    capacity: number;
}

export interface Booking {
    id: string;
    resource_id: string;
    attendee_id: string;
    status: BookingStatus;
    waitlisted: boolean;
    starts_at: string;
    ends_at: string;
    requested_at: string;
}

/** Une colonne du planning, calculée côté serveur. */
export interface PlanningDay {
    date: string;
    taken_hours: number[];
}

/** La proposition de liste d'attente, flashée quand la ressource est complète. */
export interface WaitlistOffer {
    resource_id: string;
    starts_at: string;
    ends_at: string;
}

export interface Viewer {
    name: string;
    email: string;
}

/** Les props partagées par `HandleInertiaRequests::share`. */
export interface SharedProps {
    name: string;
    auth: { user: Viewer | null };
    [key: string]: unknown;
}
