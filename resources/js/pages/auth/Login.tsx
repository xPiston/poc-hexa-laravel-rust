import { Form, Head } from '@inertiajs/react';
import { CalendarCheck } from 'lucide-react';

import { FlashToaster } from '@/components/FlashToaster';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input, Label } from '@/components/ui/form';
import { useTheme } from '@/hooks/use-theme';

export default function Login() {
    const { theme } = useTheme();

    return (
        <>
            <Head title="Connexion" />
            <div className="flex min-h-screen items-center justify-center px-4">
                <Card className="w-full max-w-sm">
                    <CardHeader className="items-center text-center">
                        <div className="mb-2 flex h-12 w-12 items-center justify-center rounded-xl bg-primary/10">
                            <CalendarCheck className="h-6 w-6 text-primary" />
                        </div>
                        <CardTitle>Réservation de créneaux</CardTitle>
                        <CardDescription>POC architecture hexagonale · connectez-vous pour continuer</CardDescription>
                    </CardHeader>
                    <CardContent>
                        {/*
                          Le composant <Form> d'Inertia poste vers la même route
                          que la page : pas de client HTTP, pas de jeton à
                          stocker, et les erreurs de validation reviennent
                          seules dans `errors`. C'est la différence la plus
                          nette avec la version SPA du POC, qui gardait un
                          Bearer token dans le localStorage.
                        */}
                        <Form action="/login" method="post" className="space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div className="space-y-1.5">
                                        <Label htmlFor="email">Email</Label>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            defaultValue="alice@booking.test"
                                            autoComplete="email"
                                            required
                                        />
                                        {errors.email && <p className="text-xs text-destructive">{errors.email}</p>}
                                    </div>
                                    <div className="space-y-1.5">
                                        <Label htmlFor="password">Mot de passe</Label>
                                        <Input
                                            id="password"
                                            name="password"
                                            type="password"
                                            defaultValue="password"
                                            autoComplete="current-password"
                                            required
                                        />
                                        {errors.password && (
                                            <p className="text-xs text-destructive">{errors.password}</p>
                                        )}
                                    </div>
                                    <Button type="submit" className="w-full" disabled={processing}>
                                        {processing ? 'Connexion…' : 'Se connecter'}
                                    </Button>
                                    <p className="text-center text-xs text-muted-foreground">
                                        Démo : alice@booking.test / password
                                    </p>
                                </>
                            )}
                        </Form>
                    </CardContent>
                </Card>
            </div>
            <FlashToaster theme={theme} />
        </>
    );
}
