import { Head, router, usePage } from '@inertiajs/react';
import { format, parseISO } from 'date-fns';
import { fr } from 'date-fns/locale';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';

import { Card } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Select } from '@/components/ui/form';
import { AppLayout } from '@/layouts/AppLayout';
import type { PlanningDay, Resource, WaitlistOffer } from '@/types';

interface Props {
    resources: Resource[];
    resource_id: string;
    week: number;
    hours: number[];
    days: PlanningDay[];
}

interface Selection {
    date: string;
    hour: number;
}

const pad = (hour: number) => String(hour).padStart(2, '0');

/** Le format naïf attendu par le formulaire, interprété en UTC côté serveur. */
const instant = (date: string, hour: number) => `${date}T${pad(hour)}:00:00`;

export default function Planning({ resources, resource_id, week, hours, days }: Props) {
    const { flash } = usePage();
    const [selection, setSelection] = useState<Selection | null>(null);
    const [offer, setOffer] = useState<WaitlistOffer | null>(null);
    const [submitting, setSubmitting] = useState(false);

    const selected = resources.find((resource) => resource.id === resource_id);

    // La ressource est complète : le serveur a flashé le créneau demandé, et la
    // boîte de dialogue rouvre pour proposer la liste d'attente. C'est le même
    // enchaînement en deux temps que la version REST, où cette étape était
    // déclenchée par un 409.
    useEffect(() => {
        const flashed = flash.waitlist_offer as WaitlistOffer | undefined;

        if (flashed) {
            setOffer(flashed);
            setSelection(null);
        }
    }, [flash]);

    const openSlot = (date: string, hour: number) => {
        if (new Date(`${date}T${pad(hour)}:00:00Z`) < new Date()) {
            toast.warning('Impossible de réserver dans le passé');

            return;
        }

        setOffer(null);
        setSelection({ date, hour });
    };

    const close = () => {
        setSelection(null);
        setOffer(null);
    };

    const book = (payload: WaitlistOffer, joinWaitlist: boolean) => {
        setSubmitting(true);

        router.post(
            '/bookings',
            { ...payload, join_waitlist: joinWaitlist },
            {
                preserveScroll: true,
                onFinish: () => {
                    setSubmitting(false);
                    setSelection(null);
                },
            },
        );
    };

    const weekLabel =
        days.length > 0
            ? `${format(parseISO(days[0].date), 'dd MMM', { locale: fr })} – ${format(
                  parseISO(days[days.length - 1].date),
                  'dd MMM',
                  { locale: fr },
              )}`
            : '';

    const goToWeek = (offset: number) =>
        router.get('/', { resource: resource_id, week: week + offset }, { preserveScroll: true, preserveState: true });

    const slotInWords = (date: string, hour: number) =>
        `${format(parseISO(date), 'EEEE dd MMM', { locale: fr })} de ${pad(hour)}:00 → ${pad(hour + 1)}:00`;

    return (
        <AppLayout>
            <Head title="Planning" />
            <div className="space-y-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-bold tracking-tight">Planning</h1>
                        <p className="text-sm text-muted-foreground">
                            Cliquez sur un créneau libre pour réserver. Les heures sont en UTC.
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <Select
                            value={resource_id}
                            onChange={(event) =>
                                router.get(
                                    '/',
                                    { resource: event.target.value, week },
                                    { preserveScroll: true, preserveState: true, replace: true },
                                )
                            }
                        >
                            {resources.map((resource) => (
                                <option key={resource.id} value={resource.id}>
                                    {resource.name} {resource.capacity > 1 ? `(capacité ${resource.capacity})` : ''}
                                </option>
                            ))}
                        </Select>
                        <div className="flex items-center gap-1">
                            <Button
                                variant="outline"
                                size="icon"
                                aria-label="Semaine précédente"
                                onClick={() => goToWeek(-1)}
                            >
                                <ChevronLeft className="h-4 w-4" />
                            </Button>
                            <span className="min-w-[9rem] text-center text-sm font-medium">{weekLabel}</span>
                            <Button
                                variant="outline"
                                size="icon"
                                aria-label="Semaine suivante"
                                onClick={() => goToWeek(1)}
                            >
                                <ChevronRight className="h-4 w-4" />
                            </Button>
                        </div>
                    </div>
                </div>

                <Card className="overflow-x-auto">
                    <div className="min-w-[720px]">
                        <div className="grid grid-cols-8 border-b bg-muted/40 text-xs font-medium">
                            <div className="p-2 text-muted-foreground">Heure</div>
                            {days.map((day) => (
                                <div key={day.date} className="p-2 text-center">
                                    <div className="capitalize">
                                        {format(parseISO(day.date), 'EEE', { locale: fr })}
                                    </div>
                                    <div className="text-muted-foreground">{format(parseISO(day.date), 'dd/MM')}</div>
                                </div>
                            ))}
                        </div>

                        {hours.map((hour) => (
                            <div key={hour} className="grid grid-cols-8 border-b last:border-0">
                                <div className="p-2 text-xs text-muted-foreground">{`${hour}:00`}</div>
                                {days.map((day) => (
                                    <div key={`${day.date}-${hour}`} className="border-l p-1">
                                        {day.taken_hours.includes(hour) ? (
                                            <div className="flex h-9 items-center justify-center rounded-md bg-primary/15 text-xs font-medium text-primary">
                                                Occupé
                                            </div>
                                        ) : (
                                            <button
                                                type="button"
                                                onClick={() => openSlot(day.date, hour)}
                                                className="h-9 w-full rounded-md text-xs text-muted-foreground transition-colors hover:bg-secondary"
                                            >
                                                libre
                                            </button>
                                        )}
                                    </div>
                                ))}
                            </div>
                        ))}
                    </div>
                </Card>
            </div>

            <Dialog open={selection !== null || offer !== null} onClose={close}>
                <DialogHeader>
                    <DialogTitle>{offer ? 'Ressource complète' : 'Nouvelle réservation'}</DialogTitle>
                    <DialogDescription>
                        {selected && selection && `${selected.name} · ${slotInWords(selection.date, selection.hour)}`}
                        {selected &&
                            offer &&
                            `${selected.name} · ${format(parseISO(offer.starts_at), "EEEE dd MMM 'de' HH:mm", {
                                locale: fr,
                            })} → ${format(parseISO(offer.ends_at), 'HH:mm')}`}
                    </DialogDescription>
                </DialogHeader>

                {offer ? (
                    <>
                        <p className="text-sm text-muted-foreground">
                            Ce créneau est déjà réservé. Souhaitez-vous rejoindre la liste d'attente ? Vous serez
                            automatiquement promu et notifié si une place se libère.
                        </p>
                        <DialogFooter>
                            <Button variant="outline" onClick={close}>
                                Annuler
                            </Button>
                            <Button onClick={() => book(offer, true)} disabled={submitting}>
                                Rejoindre la liste d'attente
                            </Button>
                        </DialogFooter>
                    </>
                ) : (
                    selection && (
                        <>
                            <p className="text-sm text-muted-foreground">
                                La réservation sera créée en statut <strong>En attente</strong>, puis à confirmer depuis
                                « Mes réservations ».
                            </p>
                            <DialogFooter>
                                <Button variant="outline" onClick={close}>
                                    Annuler
                                </Button>
                                <Button
                                    onClick={() =>
                                        book(
                                            {
                                                resource_id,
                                                starts_at: instant(selection.date, selection.hour),
                                                ends_at: instant(selection.date, selection.hour + 1),
                                            },
                                            false,
                                        )
                                    }
                                    disabled={submitting}
                                >
                                    {submitting ? 'Réservation…' : 'Réserver'}
                                </Button>
                            </DialogFooter>
                        </>
                    )
                )}
            </Dialog>
        </AppLayout>
    );
}
