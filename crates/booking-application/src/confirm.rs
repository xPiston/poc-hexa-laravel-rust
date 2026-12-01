use std::sync::Arc;

use async_trait::async_trait;
use booking_domain::{BookingId, BookingRepository, DomainError, ResourceRepository, SlotAvailabilityChecker};

use crate::commands::ConfirmBookingCommand;
use crate::errors::{UseCaseError, UseCaseResult};
use crate::ports::ConfirmBooking;
use crate::results::BookingResult;

/// Traite la transition EN_ATTENTE -> CONFIRMEE.
///
/// La disponibilite est RE-VERIFIEE au moment de la confirmation : une
/// creation ne pose qu'un « hold » EN_ATTENTE qui ne consomme pas la capacite.
/// Deux personnes peuvent donc tenir le meme creneau ; la premiere qui
/// confirme gagne, la seconde recoit `ResourceFull`. C'est un modele
/// optimiste, realiste, et entierement teste.
pub struct ConfirmBookingHandler {
    bookings: Arc<dyn BookingRepository>,
    resources: Arc<dyn ResourceRepository>,
    availability: SlotAvailabilityChecker,
}

impl ConfirmBookingHandler {
    pub fn new(bookings: Arc<dyn BookingRepository>, resources: Arc<dyn ResourceRepository>) -> Self {
        Self {
            bookings,
            resources,
            availability: SlotAvailabilityChecker,
        }
    }
}

#[async_trait]
impl ConfirmBooking for ConfirmBookingHandler {
    async fn handle(&self, command: ConfirmBookingCommand) -> UseCaseResult<BookingResult> {
        let booking_id = BookingId::parse(&command.booking_id)?;

        let mut booking = self
            .bookings
            .of_id(&booking_id)
            .await?
            .ok_or_else(|| UseCaseError::BookingNotFound(booking_id.clone()))?;

        let resource = self
            .resources
            .of_id(booking.resource_id())
            .await?
            .ok_or_else(|| UseCaseError::ResourceNotFound(booking.resource_id().clone()))?;

        // Reservations concurrentes sur le creneau, en excluant celle que l'on
        // est justement en train de confirmer.
        let others: Vec<_> = self
            .bookings
            .overlapping(booking.resource_id(), booking.slot())
            .await?
            .into_iter()
            .filter(|other| other.id() != &booking_id)
            .collect();

        if !self.availability.is_available(&resource, booking.slot(), &others) {
            return Err(DomainError::ResourceFull {
                resource_id: booking.resource_id().clone(),
                slot: *booking.slot(),
            }
            .into());
        }

        booking.confirm()?;
        self.bookings.save(&booking).await?;

        Ok(BookingResult::from(&booking))
    }
}
