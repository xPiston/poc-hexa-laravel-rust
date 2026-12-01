use crate::booking::Booking;
use crate::resource::Resource;
use crate::status::BookingStatus;
use crate::time_slot::TimeSlot;

/// Decide si un creneau est disponible sur une ressource.
///
/// POURQUOI un service et pas une methode de l'entite ?
///   - La disponibilite depend de PLUSIEURS reservations (les autres bookings
///     de la ressource), pas d'un seul agregat. Cette logique n'appartient
///     donc a aucune entite en particulier : c'est un « Domain Service » au
///     sens DDD.
///   - Il reste PUR : on lui passe les reservations existantes (fournies par
///     le depot cote application), il ne va rien chercher lui-meme.
///
/// Regle : disponible si le nombre de reservations CONFIRMEES qui chevauchent
/// le creneau est strictement inferieur a la capacite de la ressource.
#[derive(Debug, Clone, Copy, Default)]
pub struct SlotAvailabilityChecker;

impl SlotAvailabilityChecker {
    pub fn is_available(&self, resource: &Resource, slot: &TimeSlot, existing: &[Booking]) -> bool {
        self.confirmed_overlap_count(slot, existing) < resource.capacity()
    }

    fn confirmed_overlap_count(&self, slot: &TimeSlot, existing: &[Booking]) -> u32 {
        existing
            .iter()
            .filter(|booking| booking.status() == BookingStatus::Confirmed && booking.slot().overlaps(slot))
            .count() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Instant;
    use crate::id::{AttendeeId, BookingId, ResourceId};

    fn at(hour: i64) -> Instant {
        Instant::from_second(hour * 3600).unwrap()
    }

    fn slot(from: i64, to: i64) -> TimeSlot {
        TimeSlot::new(at(from), at(to)).unwrap()
    }

    fn resource(capacity: u32) -> Resource {
        Resource::new(ResourceId::generate(), "Espace", capacity).unwrap()
    }

    fn booking(slot: TimeSlot, confirmed: bool) -> Booking {
        let mut booking = Booking::request(
            BookingId::generate(),
            ResourceId::generate(),
            AttendeeId::generate(),
            slot,
            at(0),
            false,
        );
        if confirmed {
            booking.confirm().unwrap();
        }
        booking
    }

    #[test]
    fn an_empty_resource_is_available() {
        assert!(SlotAvailabilityChecker.is_available(&resource(1), &slot(10, 11), &[]));
    }

    #[test]
    fn a_confirmed_overlap_fills_a_resource_of_capacity_one() {
        let taken = [booking(slot(10, 11), true)];

        assert!(!SlotAvailabilityChecker.is_available(&resource(1), &slot(10, 11), &taken));
    }

    #[test]
    fn a_pending_booking_does_not_consume_capacity() {
        let holds = [booking(slot(10, 11), false)];

        assert!(SlotAvailabilityChecker.is_available(&resource(1), &slot(10, 11), &holds));
    }

    #[test]
    fn capacity_counts_only_the_overlapping_confirmed_bookings() {
        let taken = [
            booking(slot(10, 11), true),
            booking(slot(10, 11), true),
            booking(slot(14, 15), true), // ailleurs dans la journee
        ];

        assert!(SlotAvailabilityChecker.is_available(&resource(3), &slot(10, 11), &taken));
        assert!(!SlotAvailabilityChecker.is_available(&resource(2), &slot(10, 11), &taken));
    }

    #[test]
    fn a_touching_booking_leaves_the_slot_free() {
        let taken = [booking(slot(11, 12), true)];

        assert!(SlotAvailabilityChecker.is_available(&resource(1), &slot(10, 11), &taken));
    }
}
