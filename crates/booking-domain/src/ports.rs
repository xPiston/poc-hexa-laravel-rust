use async_trait::async_trait;

use crate::Instant;
use crate::booking::Booking;
use crate::errors::PortResult;
use crate::id::{AttendeeId, BookingId, ResourceId};
use crate::resource::Resource;
use crate::time_slot::TimeSlot;

// Les PORTS SORTANTS (driven ports). Ce fichier est le contrat que les
// adapters doivent remplir, et la frontiere exacte de l'hexagone : tout ce qui
// est au-dessus (entites, services) ne connait que ces traits.

/// Persiste les reservations.
///
/// Le domaine exprime ce port dans SON vocabulaire (`Booking`, `TimeSlot`,
/// `BookingId`), jamais dans celui d'une techno. Il ignore totalement s'il y a
/// derriere PostgreSQL, une `HashMap` ou une API distante. Deux
/// implementations dans ce POC : `RecordBookingRepository` (les modeles
/// Laravel, cote `src/infrastructure`) et `InMemoryBookingRepository` (pour
/// les tests de use cases, sans base).
#[async_trait]
pub trait BookingRepository: Send + Sync {
    async fn save(&self, booking: &Booking) -> PortResult<()>;

    /// `None` si la reservation n'existe pas.
    async fn of_id(&self, id: &BookingId) -> PortResult<Option<Booking>>;

    /// Les reservations (tous statuts) de la ressource dont le creneau
    /// chevauche celui passe en argument. Le use case y applique la regle de
    /// capacite.
    async fn overlapping(&self, resource_id: &ResourceId, slot: &TimeSlot) -> PortResult<Vec<Booking>>;

    /// Les reservations confirmees restantes sur la ressource, pour
    /// recalculer la disponibilite lors d'une promotion de liste d'attente.
    async fn confirmed_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>>;

    /// Les demandes EN_ATTENTE en liste d'attente sur la ressource.
    async fn waitlisted_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>>;

    /// Les reservations EN_ATTENTE demandees avant l'instant donne
    /// (candidates a l'expiration par le planificateur).
    async fn pending_requested_before(&self, threshold: Instant) -> PortResult<Vec<Booking>>;

    /// Toutes les reservations d'un participant (pour l'espace « mes
    /// reservations »).
    async fn for_attendee(&self, attendee_id: &AttendeeId) -> PortResult<Vec<Booking>>;
}

/// Donne acces aux ressources reservables.
#[async_trait]
pub trait ResourceRepository: Send + Sync {
    /// `None` si la ressource n'existe pas.
    async fn of_id(&self, id: &ResourceId) -> PortResult<Option<Resource>>;

    async fn all(&self) -> PortResult<Vec<Resource>>;
}

/// La source de temps.
///
/// On n'appelle JAMAIS l'horloge systeme dans le domaine ou les use cases. Le
/// temps est une DEPENDANCE injectee, ce qui rend toute la logique temporelle
/// (expiration, penalite d'annulation, passe/futur) 100 % deterministe et
/// testable via une horloge figee.
///
/// L'implementation reelle appelle `laravel::now()`, donc `app.travel(..)`
/// deplace aussi le temps du domaine dans les tests HTTP : on garde la purete
/// du domaine SANS perdre le voyage dans le temps du framework.
pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;
}

/// Notifie le participant.
///
/// Le domaine exprime QUOI notifier (rappel de creneau, promotion depuis la
/// liste d'attente), jamais COMMENT (email, SMS, log...). Le canal reel est un
/// detail d'infrastructure.
#[async_trait]
pub trait Notifier: Send + Sync {
    async fn remind_upcoming(&self, booking: &Booking) -> PortResult<()>;

    async fn notify_waitlist_promotion(&self, booking: &Booking) -> PortResult<()>;
}
