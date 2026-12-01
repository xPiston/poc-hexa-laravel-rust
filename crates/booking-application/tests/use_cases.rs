//! Les tests des use cases, sans base de donnees, sans serveur, sans
//! conteneur.
//!
//! C'est le benefice le plus concret de l'hexagone : tout ce que ces tests
//! branchent, ce sont quatre doubles en memoire et une horloge figee. Ils
//! tournent en quelques millisecondes et couvrent pourtant les regles qui
//! comptent — machine a etats, capacite, penalite, liste d'attente,
//! expiration.

use std::sync::Arc;

use booking_application::testing::{
    FixedClock, InMemoryBookingRepository, InMemoryResourceRepository, RecordingNotifier,
};
use booking_application::{
    CancelBooking, CancelBookingCommand, CancelBookingHandler, ConfirmBooking, ConfirmBookingCommand,
    ConfirmBookingHandler, CreateBooking, CreateBookingCommand, CreateBookingHandler, ExpirePendingBookings,
    ExpirePendingBookingsHandler, PromoteFromWaitlistHandler, UseCaseError,
};
use booking_domain::{
    AttendeeId, Booking, BookingConstraints, BookingId, BookingRepository, BookingStatus, CancellationPolicy,
    DomainError, Instant, Resource, ResourceId, TimeSlot,
};

/// Lundi 5 janvier 2026, 8 h UTC. Toutes les dates des tests sont relatives a
/// cet instant, et l'horloge ne bouge que quand un test le demande.
const NOW: &str = "2026-01-05T08:00:00Z";

fn instant(value: &str) -> Instant {
    value.parse().expect("instant de test invalide")
}

/// Un hexagone complet, cable sur des doubles.
struct Harness {
    bookings: Arc<InMemoryBookingRepository>,
    clock: Arc<FixedClock>,
    notifier: Arc<RecordingNotifier>,
    resource: Resource,
    other_resource: Resource,
    alice: AttendeeId,
    bob: AttendeeId,
    create: CreateBookingHandler,
    confirm: ConfirmBookingHandler,
    cancel: CancelBookingHandler,
    expire: ExpirePendingBookingsHandler,
}

impl Harness {
    fn new(capacity: u32) -> Self {
        let resource = Resource::new(ResourceId::generate(), "Salle Everest", capacity).unwrap();
        let other_resource = Resource::new(ResourceId::generate(), "Salle Mont-Blanc", 1).unwrap();

        let bookings = Arc::new(InMemoryBookingRepository::default());
        let resources = Arc::new(InMemoryResourceRepository::with(vec![
            resource.clone(),
            other_resource.clone(),
        ]));
        let clock = Arc::new(FixedClock::at(instant(NOW)));
        let notifier = Arc::new(RecordingNotifier::default());

        let promote = Arc::new(PromoteFromWaitlistHandler::new(
            bookings.clone(),
            resources.clone(),
            notifier.clone(),
        ));

        Self {
            create: CreateBookingHandler::new(
                bookings.clone(),
                resources.clone(),
                clock.clone(),
                BookingConstraints::default(),
            ),
            confirm: ConfirmBookingHandler::new(bookings.clone(), resources.clone()),
            cancel: CancelBookingHandler::new(bookings.clone(), promote, clock.clone(), CancellationPolicy::default()),
            expire: ExpirePendingBookingsHandler::new(bookings.clone(), clock.clone(), BookingConstraints::default()),
            bookings,
            clock,
            notifier,
            resource,
            other_resource,
            alice: AttendeeId::generate(),
            bob: AttendeeId::generate(),
        }
    }

    /// Pose une reservation dans le depot : le decor d'un test, pas son sujet.
    async fn seed(&self, booking: Booking) -> BookingId {
        let id = booking.id().clone();
        self.bookings.save(&booking).await.unwrap();

        id
    }

    fn command(&self, attendee: &AttendeeId, starts_at: &str, ends_at: &str) -> CreateBookingCommand {
        CreateBookingCommand {
            resource_id: self.resource.id().to_string(),
            attendee_id: attendee.to_string(),
            starts_at: starts_at.to_owned(),
            ends_at: ends_at.to_owned(),
            join_waitlist_if_full: false,
        }
    }

    /// Une reservation deja confirmee, posee directement dans le depot : le
    /// decor d'un test, pas son sujet.
    fn confirmed(&self, attendee: &AttendeeId, starts_at: &str, ends_at: &str) -> Booking {
        let mut booking = Booking::request(
            BookingId::generate(),
            self.resource.id().clone(),
            attendee.clone(),
            TimeSlot::new(instant(starts_at), instant(ends_at)).unwrap(),
            instant(NOW),
            false,
        );
        booking.confirm().unwrap();
        booking
    }

    fn waiting(&self, attendee: &AttendeeId, starts_at: &str, ends_at: &str) -> Booking {
        Booking::request(
            BookingId::generate(),
            self.resource.id().clone(),
            attendee.clone(),
            TimeSlot::new(instant(starts_at), instant(ends_at)).unwrap(),
            instant(NOW),
            true,
        )
    }

    fn stored(&self, id: &str) -> Booking {
        let id = BookingId::parse(id).unwrap();

        self.bookings
            .all()
            .into_iter()
            .find(|booking| booking.id() == &id)
            .expect("reservation absente du depot")
    }
}

// ---------------------------------------------------------------------------
// Creation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_free_slot_creates_a_pending_booking() {
    let app = Harness::new(1);

    let result = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await
        .unwrap();

    assert_eq!(result.status, "EN_ATTENTE");
    assert!(!result.waitlisted);
    assert_eq!(app.bookings.all().len(), 1);
}

#[tokio::test]
async fn a_full_resource_is_refused() {
    let app = Harness::new(1);
    app.seed(app.confirmed(&app.bob, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await;

    let error = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T10:30:00Z", "2026-01-05T11:30:00Z"))
        .await
        .unwrap_err();

    assert!(matches!(error, UseCaseError::Rule(DomainError::ResourceFull { .. })));
}

#[tokio::test]
async fn a_full_resource_accepts_a_waitlist_request() {
    let app = Harness::new(1);
    app.seed(app.confirmed(&app.bob, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await;

    let mut command = app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z");
    command.join_waitlist_if_full = true;

    let result = app.create.handle(command).await.unwrap();

    assert!(result.waitlisted);
    assert_eq!(result.status, "EN_ATTENTE");
}

#[tokio::test]
async fn capacity_lets_several_bookings_share_the_slot() {
    let app = Harness::new(2);
    app.seed(app.confirmed(&app.bob, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await;

    let result = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await
        .unwrap();

    assert!(!result.waitlisted);
}

#[tokio::test]
async fn a_slot_in_the_past_is_refused() {
    let app = Harness::new(1);

    let error = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T07:00:00Z", "2026-01-05T07:30:00Z"))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        UseCaseError::Rule(DomainError::BookingInThePast { .. })
    ));
}

#[tokio::test]
async fn a_slot_beyond_the_horizon_is_refused() {
    let app = Harness::new(1);

    let error = app
        .create
        .handle(app.command(&app.alice, "2026-03-05T10:00:00Z", "2026-03-05T11:00:00Z"))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        UseCaseError::Rule(DomainError::BookingTooFarInAdvance { .. })
    ));
}

#[tokio::test]
async fn an_unknown_resource_is_not_found() {
    let app = Harness::new(1);

    let mut command = app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z");
    command.resource_id = ResourceId::generate().to_string();

    let error = app.create.handle(command).await.unwrap_err();

    assert!(matches!(error, UseCaseError::ResourceNotFound(_)));
}

#[tokio::test]
async fn an_identifier_that_is_not_a_uuid_is_refused_before_any_query() {
    let app = Harness::new(1);

    let mut command = app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z");
    command.resource_id = "salle-everest".to_owned();

    let error = app.create.handle(command).await.unwrap_err();

    assert!(matches!(
        error,
        UseCaseError::Rule(DomainError::InvalidIdentifier { .. })
    ));
}

#[tokio::test]
async fn a_date_that_cannot_be_read_is_input_and_not_a_crash() {
    let app = Harness::new(1);

    let error = app
        .create
        .handle(app.command(&app.alice, "demain matin", "2026-01-05T11:00:00Z"))
        .await
        .unwrap_err();

    assert!(matches!(error, UseCaseError::UnreadableInstant(_)));
}

// ---------------------------------------------------------------------------
// Confirmation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn confirming_a_pending_booking_consumes_the_capacity() {
    let app = Harness::new(1);

    let created = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await
        .unwrap();

    let confirmed = app
        .confirm
        .handle(ConfirmBookingCommand {
            booking_id: created.booking_id.clone(),
        })
        .await
        .unwrap();

    assert_eq!(confirmed.status, "CONFIRMEE");
    assert_eq!(app.stored(&created.booking_id).status(), BookingStatus::Confirmed);
}

/// Deux personnes peuvent tenir le meme creneau en EN_ATTENTE : un « hold » ne
/// consomme pas la capacite. La premiere qui confirme gagne.
#[tokio::test]
async fn the_second_person_to_confirm_the_same_slot_loses() {
    let app = Harness::new(1);

    let alice = app
        .create
        .handle(app.command(&app.alice, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await
        .unwrap();
    let bob = app
        .create
        .handle(app.command(&app.bob, "2026-01-05T10:00:00Z", "2026-01-05T11:00:00Z"))
        .await
        .unwrap();

    app.confirm
        .handle(ConfirmBookingCommand {
            booking_id: alice.booking_id,
        })
        .await
        .unwrap();

    let error = app
        .confirm
        .handle(ConfirmBookingCommand {
            booking_id: bob.booking_id,
        })
        .await
        .unwrap_err();

    assert!(matches!(error, UseCaseError::Rule(DomainError::ResourceFull { .. })));
}

#[tokio::test]
async fn an_unknown_booking_is_not_found() {
    let app = Harness::new(1);

    let error = app
        .confirm
        .handle(ConfirmBookingCommand {
            booking_id: BookingId::generate().to_string(),
        })
        .await
        .unwrap_err();

    assert!(matches!(error, UseCaseError::BookingNotFound(_)));
}

// ---------------------------------------------------------------------------
// Annulation et liste d'attente
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cancelling_well_before_the_slot_costs_nothing() {
    let app = Harness::new(1);
    let id = app
        .seed(app.confirmed(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await;

    let result = app
        .cancel
        .handle(CancelBookingCommand {
            booking_id: id.to_string(),
        })
        .await
        .unwrap();

    assert_eq!(result.status, "ANNULEE");
    assert!(!result.penalty_applied);
    assert!(result.promoted_booking_id.is_none());
}

#[tokio::test]
async fn cancelling_inside_the_last_day_applies_the_penalty() {
    let app = Harness::new(1);
    let id = app
        .seed(app.confirmed(&app.alice, "2026-01-05T20:00:00Z", "2026-01-05T21:00:00Z"))
        .await;

    let result = app
        .cancel
        .handle(CancelBookingCommand {
            booking_id: id.to_string(),
        })
        .await
        .unwrap();

    assert_eq!(result.status, "ANNULEE_AVEC_PENALITE");
    assert!(result.penalty_applied);
}

#[tokio::test]
async fn a_pending_booking_cannot_be_cancelled() {
    let app = Harness::new(1);

    let created = app
        .create
        .handle(app.command(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await
        .unwrap();

    let error = app
        .cancel
        .handle(CancelBookingCommand {
            booking_id: created.booking_id,
        })
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        UseCaseError::Rule(DomainError::InvalidBookingTransition { .. })
    ));
}

/// Le scenario qui justifie a lui seul la composition de use cases : annuler
/// declenche la promotion, qui persiste ET notifie.
#[tokio::test]
async fn cancelling_promotes_the_first_person_waiting_and_notifies_them() {
    let app = Harness::new(1);
    let alices_id = app
        .seed(app.confirmed(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await;
    let bobs_id = app
        .seed(app.waiting(&app.bob, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await;

    let result = app
        .cancel
        .handle(CancelBookingCommand {
            booking_id: alices_id.to_string(),
        })
        .await
        .unwrap();

    assert_eq!(result.promoted_booking_id.as_deref(), Some(bobs_id.as_str()));
    assert_eq!(app.stored(bobs_id.as_str()).status(), BookingStatus::Confirmed);
    assert_eq!(app.notifier.promotions(), vec![bobs_id]);
}

#[tokio::test]
async fn nobody_waiting_means_nobody_notified() {
    let app = Harness::new(1);
    let id = app
        .seed(app.confirmed(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await;

    app.cancel
        .handle(CancelBookingCommand {
            booking_id: id.to_string(),
        })
        .await
        .unwrap();

    assert!(app.notifier.promotions().is_empty());
}

// ---------------------------------------------------------------------------
// Expiration
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_hold_left_unconfirmed_expires_and_a_fresh_one_does_not() {
    let app = Harness::new(1);

    let stale = app
        .create
        .handle(app.command(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await
        .unwrap();

    // Un quart d'heure plus tard, le hold d'Alice a expire. Celui que Bob pose
    // maintenant, non.
    app.clock.travel(15 * 60);

    let fresh = app
        .create
        .handle(app.command(&app.bob, "2026-01-09T10:00:00Z", "2026-01-09T11:00:00Z"))
        .await
        .unwrap();

    let result = app.expire.handle().await.unwrap();

    assert_eq!(result.expired_count, 1);
    assert_eq!(app.stored(&stale.booking_id).status(), BookingStatus::Expired);
    assert_eq!(app.stored(&fresh.booking_id).status(), BookingStatus::Pending);
}

#[tokio::test]
async fn expiring_twice_expires_nothing_the_second_time() {
    let app = Harness::new(1);

    app.create
        .handle(app.command(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await
        .unwrap();
    app.clock.travel(15 * 60);

    assert_eq!(app.expire.handle().await.unwrap().expired_count, 1);
    assert_eq!(app.expire.handle().await.unwrap().expired_count, 0);
}

#[tokio::test]
async fn a_confirmed_booking_never_expires() {
    let app = Harness::new(1);
    let id = app
        .seed(app.confirmed(&app.alice, "2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z"))
        .await;

    app.clock.travel(30 * 24 * 3600);

    assert_eq!(app.expire.handle().await.unwrap().expired_count, 0);
    assert_eq!(app.stored(id.as_str()).status(), BookingStatus::Confirmed);
}

// ---------------------------------------------------------------------------
// Le cycle complet
// ---------------------------------------------------------------------------

/// Alice reserve et confirme ; Bob arrive trop tard et prend la liste
/// d'attente ; Alice annule ; Bob est promu et notifie. C'est le parcours que
/// la demo raconte, joue en memoire.
#[tokio::test]
async fn the_whole_story_in_memory() {
    let app = Harness::new(1);
    let slot = ("2026-01-08T10:00:00Z", "2026-01-08T11:00:00Z");

    let alices = app
        .create
        .handle(app.command(&app.alice, slot.0, slot.1))
        .await
        .unwrap();
    app.confirm
        .handle(ConfirmBookingCommand {
            booking_id: alices.booking_id.clone(),
        })
        .await
        .unwrap();

    let refused = app
        .create
        .handle(app.command(&app.bob, slot.0, slot.1))
        .await
        .unwrap_err();
    assert!(matches!(refused, UseCaseError::Rule(DomainError::ResourceFull { .. })));

    let mut waiting = app.command(&app.bob, slot.0, slot.1);
    waiting.join_waitlist_if_full = true;
    let bobs = app.create.handle(waiting).await.unwrap();
    assert!(bobs.waitlisted);

    let cancellation = app
        .cancel
        .handle(CancelBookingCommand {
            booking_id: alices.booking_id,
        })
        .await
        .unwrap();

    assert_eq!(
        cancellation.promoted_booking_id.as_deref(),
        Some(bobs.booking_id.as_str())
    );
    assert_eq!(app.stored(&bobs.booking_id).status(), BookingStatus::Confirmed);
    assert_eq!(app.notifier.reminders(), Vec::new());

    // Et la ressource de l'autre salle n'a jamais ete touchee.
    assert!(app.other_resource.capacity() == 1);
}
