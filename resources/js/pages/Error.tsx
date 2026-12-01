import { Head, Link } from '@inertiajs/react';
import { TriangleAlert } from 'lucide-react';

import { Card, CardContent } from '@/components/ui/card';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={`Erreur ${error.status}`} />
            <div className="flex min-h-screen items-center justify-center px-4">
                <Card className="w-full max-w-sm">
                    <CardContent className="flex flex-col items-center gap-3 p-8 text-center">
                        <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-destructive/10">
                            <TriangleAlert className="h-6 w-6 text-destructive" />
                        </div>
                        <span className="text-2xl font-bold tracking-tight">{error.status}</span>
                        <p className="text-sm text-muted-foreground">{error.message}</p>
                        <Link href="/" className="text-sm font-medium text-primary underline-offset-4 hover:underline">
                            Retour au planning
                        </Link>
                    </CardContent>
                </Card>
            </div>
        </>
    );
}
