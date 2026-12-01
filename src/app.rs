use std::sync::Arc;

use booking_application::{
    CancelBooking, CancelBookingHandler, ConfirmBooking, ConfirmBookingHandler, CreateBooking, CreateBookingHandler,
    ExpirePendingBookings, ExpirePendingBookingsHandler, PromoteFromWaitlist, PromoteFromWaitlistHandler,
};
use booking_domain::{BookingConstraints, BookingRepository, CancellationPolicy, Clock, Notifier, ResourceRepository};
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::infrastructure::{FrameworkClock, MailNotifier, RecordBookingRepository, RecordResourceRepository};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_services(hexagon)
}

/// LA COMPOSITION ROOT.
///
/// C'est le seul fichier qui sait quelle implementation se cache derriere
/// quel port. Changer de base de donnees, de canal de notification ou
/// d'horloge se fait ici, et nulle part ailleurs : ni le domaine, ni les use
/// cases, ni les handlers ne nomment une classe concrete.
///
/// C'est l'equivalent exact du `config/services.yaml` de la version Symfony,
/// du `CompositionRoot.java` de la version Quarkus et du `container.go` de la
/// version Go. La difference, c'est que Laravel resout les ports a la demande
/// par `Inject<dyn CreateBooking>` dans la signature d'un handler — donc
/// l'injection par interface de Symfony, sans fichier de configuration.
fn hexagon(app: &mut laravel::container::Registrar) {
    // --- Les ports SORTANTS, branches sur leurs adapters.
    app.singleton_as(|_| async { Ok(Arc::new(RecordBookingRepository) as Arc<dyn BookingRepository>) });
    app.singleton_as(|_| async { Ok(Arc::new(RecordResourceRepository) as Arc<dyn ResourceRepository>) });
    app.singleton_as(|_| async { Ok(Arc::new(FrameworkClock) as Arc<dyn Clock>) });
    app.singleton_as(|_| async { Ok(Arc::new(MailNotifier) as Arc<dyn Notifier>) });

    // --- Les ports ENTRANTS, branches sur leurs use cases.
    app.singleton_as(|app| async move {
        Ok(Arc::new(CreateBookingHandler::new(
            app.resolve::<dyn BookingRepository>().await?,
            app.resolve::<dyn ResourceRepository>().await?,
            app.resolve::<dyn Clock>().await?,
            BookingConstraints::default(),
        )) as Arc<dyn CreateBooking>)
    });

    app.singleton_as(|app| async move {
        Ok(Arc::new(ConfirmBookingHandler::new(
            app.resolve::<dyn BookingRepository>().await?,
            app.resolve::<dyn ResourceRepository>().await?,
        )) as Arc<dyn ConfirmBooking>)
    });

    app.singleton_as(|app| async move {
        Ok(Arc::new(PromoteFromWaitlistHandler::new(
            app.resolve::<dyn BookingRepository>().await?,
            app.resolve::<dyn ResourceRepository>().await?,
            app.resolve::<dyn Notifier>().await?,
        )) as Arc<dyn PromoteFromWaitlist>)
    });

    // L'annulation COMPOSE la promotion de liste d'attente, et la recoit par
    // son port entrant comme n'importe quel autre adapter.
    app.singleton_as(|app| async move {
        Ok(Arc::new(CancelBookingHandler::new(
            app.resolve::<dyn BookingRepository>().await?,
            app.resolve::<dyn PromoteFromWaitlist>().await?,
            app.resolve::<dyn Clock>().await?,
            CancellationPolicy::default(),
        )) as Arc<dyn CancelBooking>)
    });

    app.singleton_as(|app| async move {
        Ok(Arc::new(ExpirePendingBookingsHandler::new(
            app.resolve::<dyn BookingRepository>().await?,
            app.resolve::<dyn Clock>().await?,
            BookingConstraints::default(),
        )) as Arc<dyn ExpirePendingBookings>)
    });
}

pub fn create() -> Application {
    configure().create()
}
