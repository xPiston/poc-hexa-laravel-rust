//! Les doubles en memoire des ports sortants.
//!
//! Ils permettent de tester les use cases sans base de donnees, sans serveur
//! et sans conteneur : une suite de tests metier qui tourne en quelques
//! millisecondes. Les versions Go et Symfony les rangent dans la couche
//! infrastructure ; ici ils vivent dans la couche application derriere la
//! feature `testing`, parce qu'une dependance de test de `application` vers
//! `app` serait un cycle de crates. C'est le seul endroit ou le decoupage
//! s'ecarte des autres versions, et c'est le compilateur qui l'impose.

use std::sync::Mutex;

use async_trait::async_trait;
use booking_domain::{
    AttendeeId, Booking, BookingId, BookingRepository, BookingStatus, Clock, Instant, Notifier, PortResult, Resource,
    ResourceId, ResourceRepository, TimeSlot,
};

/// Un depot de reservations en memoire. `save` fait un upsert sur l'identifiant.
#[derive(Default)]
pub struct InMemoryBookingRepository {
    bookings: Mutex<Vec<Booking>>,
}

impl InMemoryBookingRepository {
    pub fn with(bookings: Vec<Booking>) -> Self {
        Self {
            bookings: Mutex::new(bookings),
        }
    }

    pub fn all(&self) -> Vec<Booking> {
        self.bookings.lock().expect("depot empoisonne").clone()
    }

    fn matching(&self, predicate: impl Fn(&Booking) -> bool) -> Vec<Booking> {
        self.bookings
            .lock()
            .expect("depot empoisonne")
            .iter()
            .filter(|booking| predicate(booking))
            .cloned()
            .collect()
    }
}

#[async_trait]
impl BookingRepository for InMemoryBookingRepository {
    async fn save(&self, booking: &Booking) -> PortResult<()> {
        let mut bookings = self.bookings.lock().expect("depot empoisonne");

        match bookings.iter().position(|stored| stored.id() == booking.id()) {
            Some(index) => bookings[index] = booking.clone(),
            None => bookings.push(booking.clone()),
        }

        Ok(())
    }

    async fn of_id(&self, id: &BookingId) -> PortResult<Option<Booking>> {
        Ok(self.matching(|booking| booking.id() == id).into_iter().next())
    }

    async fn overlapping(&self, resource_id: &ResourceId, slot: &TimeSlot) -> PortResult<Vec<Booking>> {
        Ok(self.matching(|booking| booking.resource_id() == resource_id && booking.slot().overlaps(slot)))
    }

    async fn confirmed_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>> {
        Ok(self
            .matching(|booking| booking.resource_id() == resource_id && booking.status() == BookingStatus::Confirmed))
    }

    async fn waitlisted_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>> {
        Ok(self.matching(|booking| {
            booking.resource_id() == resource_id
                && booking.is_waitlisted()
                && booking.status() == BookingStatus::Pending
        }))
    }

    async fn pending_requested_before(&self, threshold: Instant) -> PortResult<Vec<Booking>> {
        Ok(self.matching(|booking| booking.status() == BookingStatus::Pending && booking.requested_at() <= threshold))
    }

    async fn for_attendee(&self, attendee_id: &AttendeeId) -> PortResult<Vec<Booking>> {
        Ok(self.matching(|booking| booking.attendee_id() == attendee_id))
    }
}

/// Un depot de ressources en memoire, en lecture seule.
#[derive(Default)]
pub struct InMemoryResourceRepository {
    resources: Vec<Resource>,
}

impl InMemoryResourceRepository {
    pub fn with(resources: Vec<Resource>) -> Self {
        Self { resources }
    }
}

#[async_trait]
impl ResourceRepository for InMemoryResourceRepository {
    async fn of_id(&self, id: &ResourceId) -> PortResult<Option<Resource>> {
        Ok(self.resources.iter().find(|resource| resource.id() == id).cloned())
    }

    async fn all(&self) -> PortResult<Vec<Resource>> {
        Ok(self.resources.clone())
    }
}

/// Une horloge figee : c'est elle qui rend deterministes l'expiration, la
/// penalite d'annulation et le refus de reserver dans le passe.
pub struct FixedClock {
    now: Mutex<Instant>,
}

impl FixedClock {
    pub fn at(now: Instant) -> Self {
        Self { now: Mutex::new(now) }
    }

    /// Avance l'horloge, pour les tests qui ont besoin de deux instants.
    pub fn travel(&self, seconds: i64) {
        let mut now = self.now.lock().expect("horloge empoisonnee");
        *now = Instant::from_second(now.as_second() + seconds).expect("instant hors bornes");
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Instant {
        *self.now.lock().expect("horloge empoisonnee")
    }
}

/// Un notificateur qui enregistre au lieu d'envoyer, pour verifier QUI a ete
/// notifie sans toucher a un serveur de mail.
#[derive(Default)]
pub struct RecordingNotifier {
    promotions: Mutex<Vec<BookingId>>,
    reminders: Mutex<Vec<BookingId>>,
}

impl RecordingNotifier {
    pub fn promotions(&self) -> Vec<BookingId> {
        self.promotions.lock().expect("notificateur empoisonne").clone()
    }

    pub fn reminders(&self) -> Vec<BookingId> {
        self.reminders.lock().expect("notificateur empoisonne").clone()
    }
}

#[async_trait]
impl Notifier for RecordingNotifier {
    async fn remind_upcoming(&self, booking: &Booking) -> PortResult<()> {
        self.reminders
            .lock()
            .expect("notificateur empoisonne")
            .push(booking.id().clone());

        Ok(())
    }

    async fn notify_waitlist_promotion(&self, booking: &Booking) -> PortResult<()> {
        self.promotions
            .lock()
            .expect("notificateur empoisonne")
            .push(booking.id().clone());

        Ok(())
    }
}
