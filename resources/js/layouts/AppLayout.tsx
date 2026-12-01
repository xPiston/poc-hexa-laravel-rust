import { Link, router, usePage } from '@inertiajs/react';
import { CalendarDays, LogOut, Moon, Sun, Ticket } from 'lucide-react';
import type { ReactNode } from 'react';

import { FlashToaster } from '@/components/FlashToaster';
import { Button } from '@/components/ui/button';
import { useTheme } from '@/hooks/use-theme';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

export function AppLayout({ children }: { children: ReactNode }) {
    const { auth } = usePage<SharedProps>().props;
    const { url } = usePage();
    const { theme, toggle } = useTheme();

    const linkClass = (active: boolean) =>
        cn(
            'inline-flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors',
            active ? 'bg-secondary text-secondary-foreground' : 'text-muted-foreground hover:text-foreground',
        );

    return (
        <div className="min-h-screen">
            <header className="sticky top-0 z-40 border-b bg-background/80 backdrop-blur">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-4 py-3">
                    <div className="flex items-center gap-6">
                        <span className="flex items-center gap-2 font-semibold">
                            <Ticket className="h-5 w-5 text-primary" />
                            Booking
                        </span>
                        <nav className="flex items-center gap-1">
                            <Link href="/" className={linkClass(url === '/' || url.startsWith('/?'))}>
                                <CalendarDays className="h-4 w-4" /> Planning
                            </Link>
                            <Link href="/mes-reservations" className={linkClass(url.startsWith('/mes-reservations'))}>
                                <Ticket className="h-4 w-4" /> Mes réservations
                            </Link>
                        </nav>
                    </div>
                    <div className="flex items-center gap-2">
                        <Button variant="ghost" size="icon" onClick={toggle} aria-label="Basculer le thème">
                            {theme === 'dark' ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
                        </Button>
                        {auth.user && (
                            <span className="hidden text-sm text-muted-foreground sm:inline">{auth.user.name}</span>
                        )}
                        <Button variant="outline" size="sm" onClick={() => router.post('/logout')}>
                            <LogOut className="h-4 w-4" /> Déconnexion
                        </Button>
                    </div>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-4 py-8">{children}</main>
            <FlashToaster theme={theme} />
        </div>
    );
}
