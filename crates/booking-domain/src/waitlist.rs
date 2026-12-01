use crate::availability::SlotAvailabilityChecker;
use crate::booking::Booking;
use crate::errors::DomainError;
use crate::resource::Resource;
use crate::time_slot::TimeSlot;

/// Choisit et promeut la prochaine reservation en liste d'attente lorsqu'une
/// place se libere sur une ressource.
///
/// Politique : « premier arrive, premier servi » -> on trie les demandes en
/// attente par date de demande, et on promeut la premiere qui
///   1. chevauche le creneau libere,
///   2. tient dans la capacite desormais disponible.
///
/// Le service MUTE l'agregat promu (il appelle `promote_from_waitlist`) mais
/// ne declenche AUCUN effet de bord technique (pas de notification, pas de
/// sauvegarde). La notification et la persistance sont orchestrees par le use
/// case : le domaine reste pur.
///
/// Difference avec la version Go, imposee par le compilateur : la liste des
/// candidates est prise par valeur et la promue est RENDUE. En Go le service
/// mute une reservation a travers un pointeur de la tranche recue, ce qui
/// marche mais laisse l'appelant avec deux chemins vers la meme donnee. Ici
/// l'ownership rend la mutation visible dans la signature.
#[derive(Debug, Clone, Copy, Default)]
pub struct WaitlistPromotionService {
    availability: SlotAvailabilityChecker,
}

impl WaitlistPromotionService {
    pub fn new(availability: SlotAvailabilityChecker) -> Self {
        Self { availability }
    }

    /// Renvoie la reservation promue (deja passee en CONFIRMEE), ou `None` si
    /// aucune candidate ne peut etre promue.
    ///
    ///   - `confirmed` : reservations confirmees restantes sur la ressource ;
    ///   - `waitlisted` : demandes EN_ATTENTE en liste d'attente.
    pub fn promote_next(
        &self,
        resource: &Resource,
        freed_slot: &TimeSlot,
        confirmed: &[Booking],
        waitlisted: Vec<Booking>,
    ) -> Result<Option<Booking>, DomainError> {
        let mut candidates = waitlisted;
        candidates.sort_by_key(Booking::requested_at);

        for mut candidate in candidates {
            if !candidate.slot().overlaps(freed_slot) {
                continue;
            }

            if self.availability.is_available(resource, candidate.slot(), confirmed) {
                candidate.promote_from_waitlist()?;

                return Ok(Some(candidate));
            }
        }

        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Instant;
    use crate::id::{AttendeeId, BookingId, ResourceId};
    use crate::status::BookingStatus;

    fn at(hour: i64) -> Instant {
        Instant::from_second(hour * 3600).unwrap()
    }

    fn slot(from: i64, to: i64) -> TimeSlot {
        TimeSlot::new(at(from), at(to)).unwrap()
    }

    fn resource(capacity: u32) -> Resource {
        Resource::new(ResourceId::generate(), "Salle Everest", capacity).unwrap()
    }

    fn waiting(slot: TimeSlot, requested_at: i64) -> Booking {
        Booking::request(
            BookingId::generate(),
            ResourceId::generate(),
            AttendeeId::generate(),
            slot,
            at(requested_at),
            true,
        )
    }

    fn confirmed(slot: TimeSlot) -> Booking {
        let mut booking = Booking::request(
            BookingId::generate(),
            ResourceId::generate(),
            AttendeeId::generate(),
            slot,
            at(0),
            false,
        );
        booking.confirm().unwrap();
        booking
    }

    #[test]
    fn nobody_waiting_means_nobody_promoted() {
        let promoted = WaitlistPromotionService::default()
            .promote_next(&resource(1), &slot(10, 11), &[], Vec::new())
            .unwrap();

        assert!(promoted.is_none());
    }

    #[test]
    fn the_oldest_request_on_the_freed_slot_wins() {
        let newcomer = waiting(slot(10, 11), 5);
        let first_in_line = waiting(slot(10, 11), 1);
        let wanted = first_in_line.id().clone();

        let promoted = WaitlistPromotionService::default()
            .promote_next(&resource(1), &slot(10, 11), &[], vec![newcomer, first_in_line])
            .unwrap()
            .expect("quelqu'un devait etre promu");

        assert_eq!(promoted.id(), &wanted);
        assert_eq!(promoted.status(), BookingStatus::Confirmed);
    }

    #[test]
    fn somebody_waiting_on_another_slot_is_left_alone() {
        let elsewhere = waiting(slot(14, 15), 1);

        let promoted = WaitlistPromotionService::default()
            .promote_next(&resource(1), &slot(10, 11), &[], vec![elsewhere])
            .unwrap();

        assert!(promoted.is_none());
    }

    #[test]
    fn nobody_is_promoted_while_the_capacity_is_still_taken() {
        // La place liberee l'a ete sur une ressource de capacite 1 qui porte
        // encore une autre reservation confirmee sur le creneau : rien a donner.
        let still_taken = [confirmed(slot(10, 11))];

        let promoted = WaitlistPromotionService::default()
            .promote_next(
                &resource(1),
                &slot(10, 11),
                &still_taken,
                vec![waiting(slot(10, 11), 1)],
            )
            .unwrap();

        assert!(promoted.is_none());
    }

    #[test]
    fn a_candidate_that_only_partly_overlaps_is_still_eligible() {
        let promoted = WaitlistPromotionService::default()
            .promote_next(&resource(1), &slot(10, 11), &[], vec![waiting(slot(10, 12), 1)])
            .unwrap();

        assert!(promoted.is_some());
    }
}
