import { Head, router } from '@inertiajs/react';
import { differenceInHours, format, parseISO } from 'date-fns';
import { fr } from 'date-fns/locale';
import { AlertTriangle, CalendarClock, Check, X } from 'lucide-react';
import { useState } from 'react';

import { StatusBadge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { AppLayout } from '@/layouts/AppLayout';
import { readUtc } from '@/lib/utils';
import type { Booking, Resource } from '@/types';

interface Props {
    bookings: Booking[];
    resources: Resource[];
}

export default function Bookings({ bookings, resources }: Props) {
    const [busyId, setBusyId] = useState<string | null>(null);

    const names = new Map(resources.map((resource) => [resource.id, resource.name]));

    /**
     * Le même seuil que `CancellationPolicy::default()` côté domaine, mais
     * calculé ici : c'est un AVERTISSEMENT avant le clic, pas la décision. La
     * pénalité réelle est appliquée par le domaine au moment de l'annulation,
     * avec son horloge — un navigateur mal réglé ne peut pas l'éviter.
     */
    const willIncurPenalty = (booking: Booking) => differenceInHours(parseISO(booking.starts_at), new Date()) < 24;

    const act = (booking: Booking, action: 'confirmations' | 'cancellations') => {
        setBusyId(booking.id);

        router.post(
            `/bookings/${booking.id}/${action}`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setBusyId(null),
            },
        );
    };

    return (
        <AppLayout>
            <Head title="Mes réservations" />
            <div className="space-y-6">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">Mes réservations</h1>
                    <p className="text-sm text-muted-foreground">
                        Confirmez, annulez et suivez vos créneaux. Les heures sont en UTC.
                    </p>
                </div>

                {bookings.length === 0 ? (
                    <Card>
                        <CardContent className="flex flex-col items-center gap-2 py-16 text-center text-muted-foreground">
                            <CalendarClock className="h-8 w-8" />
                            <p>Aucune réservation pour l'instant. Rendez-vous sur le planning !</p>
                        </CardContent>
                    </Card>
                ) : (
                    <div className="space-y-3">
                        {bookings.map((booking) => {
                            const penalty = booking.status === 'CONFIRMEE' && willIncurPenalty(booking);
                            const busy = busyId === booking.id;

                            return (
                                <Card key={booking.id}>
                                    <CardContent className="flex flex-wrap items-center justify-between gap-4 p-4">
                                        <div className="space-y-1">
                                            <div className="flex items-center gap-2">
                                                <span className="font-medium">
                                                    {names.get(booking.resource_id) ?? 'Ressource'}
                                                </span>
                                                <StatusBadge status={booking.status} waitlisted={booking.waitlisted} />
                                            </div>
                                            <div className="text-sm text-muted-foreground">
                                                {format(readUtc(booking.starts_at), "EEEE dd MMM yyyy 'de' HH:mm", {
                                                    locale: fr,
                                                })}{' '}
                                                → {format(readUtc(booking.ends_at), 'HH:mm')}
                                            </div>
                                            {penalty && (
                                                <div className="flex items-center gap-1 text-xs text-warning">
                                                    <AlertTriangle className="h-3.5 w-3.5" />
                                                    Annulation dans moins de 24 h : pénalité applicable
                                                </div>
                                            )}
                                        </div>

                                        <div className="flex items-center gap-2">
                                            {booking.status === 'EN_ATTENTE' && !booking.waitlisted && (
                                                <Button
                                                    size="sm"
                                                    onClick={() => act(booking, 'confirmations')}
                                                    disabled={busy}
                                                >
                                                    <Check className="h-4 w-4" /> Confirmer
                                                </Button>
                                            )}
                                            {booking.status === 'CONFIRMEE' && (
                                                <Button
                                                    size="sm"
                                                    variant={penalty ? 'destructive' : 'outline'}
                                                    onClick={() => act(booking, 'cancellations')}
                                                    disabled={busy}
                                                >
                                                    <X className="h-4 w-4" /> Annuler
                                                </Button>
                                            )}
                                        </div>
                                    </CardContent>
                                </Card>
                            );
                        })}
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
