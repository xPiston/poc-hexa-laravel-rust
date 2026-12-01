use crate::Instant;
use crate::cancellation_policy::CancellationPolicy;
use crate::errors::DomainError;
use crate::id::{AttendeeId, BookingId, ResourceId};
use crate::status::BookingStatus;
use crate::time_slot::TimeSlot;

/// La racine d'agregat du contexte Reservation.
///
/// C'est le SEUL type autorise a modifier son propre statut, et il le fait
/// exclusivement via `transition_to`, qui consulte la machine a etats
/// (`BookingStatus`). Toute transition illegale echoue par erreur : il est
/// donc IMPOSSIBLE de placer une reservation dans un etat incoherent.
///
/// Les champs sont prives : l'entite ne peut etre construite que via `request`
/// ou `reconstitute`, et lue que via ses methodes. En Go et en PHP c'est une
/// convention que rien ne verifie ; en Rust c'est la visibilite de module, et
/// le compilateur refuse qu'un adapter assigne `status` directement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    id: BookingId,
    resource_id: ResourceId,
    attendee_id: AttendeeId,
    slot: TimeSlot,
    status: BookingStatus,
    waitlisted: bool,
    requested_at: Instant,
}

impl Booking {
    /// Cree une nouvelle demande de reservation, toujours EN_ATTENTE.
    ///
    /// La validation des contraintes (passe, duree, horizon) et de la
    /// disponibilite (chevauchement/capacite) est faite AVANT par le use case,
    /// car elle depend d'informations exterieures a l'agregat (l'horloge et
    /// les autres reservations de la ressource). L'agregat, lui, garantit ses
    /// invariants internes et sa machine a etats.
    ///
    /// `waitlisted` vaut `true` si la demande entre directement en liste
    /// d'attente (ressource complete + choix explicite).
    pub fn request(
        id: BookingId,
        resource_id: ResourceId,
        attendee_id: AttendeeId,
        slot: TimeSlot,
        requested_at: Instant,
        waitlisted: bool,
    ) -> Self {
        Self {
            id,
            resource_id,
            attendee_id,
            slot,
            status: BookingStatus::Pending,
            waitlisted,
            requested_at,
        }
    }

    /// Rehydrate une reservation depuis le stockage. Aucune regle n'est
    /// rejouee : on reconstruit un etat qui a deja ete valide.
    pub fn reconstitute(
        id: BookingId,
        resource_id: ResourceId,
        attendee_id: AttendeeId,
        slot: TimeSlot,
        status: BookingStatus,
        waitlisted: bool,
        requested_at: Instant,
    ) -> Self {
        Self {
            id,
            resource_id,
            attendee_id,
            slot,
            status,
            waitlisted,
            requested_at,
        }
    }

    pub fn confirm(&mut self) -> Result<(), DomainError> {
        self.transition_to(BookingStatus::Confirmed)
    }

    pub fn expire(&mut self) -> Result<(), DomainError> {
        self.transition_to(BookingStatus::Expired)
    }

    pub fn complete(&mut self) -> Result<(), DomainError> {
        self.transition_to(BookingStatus::Completed)
    }

    /// Annule la reservation et applique la penalite selon la politique
    /// fournie.
    ///
    /// Renvoie `CannotCancelBooking` si le creneau est deja passe/termine, ou
    /// `InvalidBookingTransition` si la reservation n'est pas confirmee.
    pub fn cancel(&mut self, policy: &CancellationPolicy, now: Instant) -> Result<(), DomainError> {
        if self.slot.has_ended_by(now) || self.status == BookingStatus::Completed {
            return Err(DomainError::CannotCancelBooking {
                booking_id: self.id.clone(),
            });
        }

        let target = if policy.applies_penalty(&self.slot, now) {
            BookingStatus::CancelledWithPenalty
        } else {
            BookingStatus::Cancelled
        };

        self.transition_to(target)
    }

    /// Promeut une reservation depuis la liste d'attente
    /// (EN_ATTENTE -> CONFIRMEE). Renvoie `NotWaitlisted` si la reservation
    /// n'etait pas en liste d'attente.
    pub fn promote_from_waitlist(&mut self) -> Result<(), DomainError> {
        if !self.waitlisted {
            return Err(DomainError::NotWaitlisted {
                booking_id: self.id.clone(),
            });
        }

        self.transition_to(BookingStatus::Confirmed)
    }

    /// Une reservation EN_ATTENTE est expirable si elle n'a pas ete confirmee
    /// dans le delai imparti depuis sa demande.
    pub fn is_expirable(&self, now: Instant, expiration_minutes: i64) -> bool {
        if self.status != BookingStatus::Pending {
            return false;
        }

        now.as_second() >= self.requested_at.as_second() + expiration_minutes * 60
    }

    fn transition_to(&mut self, target: BookingStatus) -> Result<(), DomainError> {
        if !self.status.can_transition_to(target) {
            return Err(DomainError::InvalidBookingTransition {
                from: self.status,
                to: target,
            });
        }

        self.status = target;

        Ok(())
    }

    pub fn id(&self) -> &BookingId {
        &self.id
    }

    pub fn resource_id(&self) -> &ResourceId {
        &self.resource_id
    }

    pub fn attendee_id(&self) -> &AttendeeId {
        &self.attendee_id
    }

    pub fn slot(&self) -> &TimeSlot {
        &self.slot
    }

    pub fn status(&self) -> BookingStatus {
        self.status
    }

    pub fn is_waitlisted(&self) -> bool {
        self.waitlisted
    }

    pub fn is_confirmed(&self) -> bool {
        self.status == BookingStatus::Confirmed
    }

    pub fn requested_at(&self) -> Instant {
        self.requested_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: i64) -> Instant {
        Instant::from_second(hour * 3600).unwrap()
    }

    /// Une reservation sur le creneau 100h-101h, demandee a 0h.
    fn pending(waitlisted: bool) -> Booking {
        Booking::request(
            BookingId::generate(),
            ResourceId::generate(),
            AttendeeId::generate(),
            TimeSlot::new(at(100), at(101)).unwrap(),
            at(0),
            waitlisted,
        )
    }

    fn confirmed() -> Booking {
        let mut booking = pending(false);
        booking.confirm().unwrap();
        booking
    }

    #[test]
    fn a_new_booking_is_pending() {
        assert_eq!(pending(false).status(), BookingStatus::Pending);
    }

    #[test]
    fn confirming_twice_is_refused_by_the_state_machine() {
        let mut booking = confirmed();

        assert_eq!(
            booking.confirm(),
            Err(DomainError::InvalidBookingTransition {
                from: BookingStatus::Confirmed,
                to: BookingStatus::Confirmed,
            })
        );
    }

    #[test]
    fn a_pending_booking_cannot_be_cancelled() {
        let mut booking = pending(false);

        assert!(matches!(
            booking.cancel(&CancellationPolicy::default(), at(10)),
            Err(DomainError::InvalidBookingTransition { .. })
        ));
    }

    #[test]
    fn cancelling_long_before_the_slot_applies_no_penalty() {
        let mut booking = confirmed();

        booking.cancel(&CancellationPolicy::default(), at(10)).unwrap();

        assert_eq!(booking.status(), BookingStatus::Cancelled);
    }

    #[test]
    fn cancelling_less_than_a_day_before_the_slot_applies_the_penalty() {
        let mut booking = confirmed();

        booking.cancel(&CancellationPolicy::default(), at(90)).unwrap();

        assert_eq!(booking.status(), BookingStatus::CancelledWithPenalty);
    }

    #[test]
    fn a_slot_that_has_already_ended_cannot_be_cancelled_at_all() {
        let mut booking = confirmed();

        assert!(matches!(
            booking.cancel(&CancellationPolicy::default(), at(200)),
            Err(DomainError::CannotCancelBooking { .. })
        ));
    }

    #[test]
    fn only_a_waitlisted_booking_can_be_promoted() {
        let mut waiting = pending(true);
        waiting.promote_from_waitlist().unwrap();
        assert_eq!(waiting.status(), BookingStatus::Confirmed);

        let mut plain = pending(false);
        assert!(matches!(
            plain.promote_from_waitlist(),
            Err(DomainError::NotWaitlisted { .. })
        ));
    }

    #[test]
    fn a_pending_booking_expires_once_its_hold_has_run_out() {
        let booking = pending(false);

        assert!(!booking.is_expirable(Instant::from_second(14 * 60).unwrap(), 15));
        assert!(booking.is_expirable(Instant::from_second(15 * 60).unwrap(), 15));
    }

    #[test]
    fn only_a_pending_booking_expires() {
        assert!(!confirmed().is_expirable(at(50), 15));
    }
}
