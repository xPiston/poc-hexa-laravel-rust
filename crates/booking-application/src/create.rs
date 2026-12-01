use std::sync::Arc;

use async_trait::async_trait;
use booking_domain::{
    AttendeeId, Booking, BookingConstraints, BookingId, BookingRepository, Clock, DomainError, ResourceId,
    ResourceRepository, SlotAvailabilityChecker, TimeSlot,
};

use crate::commands::CreateBookingCommand;
use crate::errors::{UseCaseError, UseCaseResult};
use crate::ports::CreateBooking;
use crate::results::BookingResult;
use crate::support::parse_flexible_instant;

/// Orchestre le domaine, sans contenir de regle metier lui-meme :
///   - il lit le temps via le port `Clock` (jamais l'horloge systeme) ;
///   - il delegue la validite du creneau a `BookingConstraints` ;
///   - il delegue la disponibilite a `SlotAvailabilityChecker` ;
///   - il persiste via le port `BookingRepository`.
///
/// Toutes ses dependances sont des TRAITS (ports) : il est totalement
/// decouple de PostgreSQL, du serveur HTTP, du canal de notification.
///
/// Regle de creation : une reservation nait EN_ATTENTE (un « hold »). Elle
/// devra etre confirmee (`ConfirmBookingHandler`) sous peine d'expiration
/// (`ExpirePendingBookingsHandler`).
pub struct CreateBookingHandler {
    bookings: Arc<dyn BookingRepository>,
    resources: Arc<dyn ResourceRepository>,
    availability: SlotAvailabilityChecker,
    clock: Arc<dyn Clock>,
    constraints: BookingConstraints,
}

impl CreateBookingHandler {
    pub fn new(
        bookings: Arc<dyn BookingRepository>,
        resources: Arc<dyn ResourceRepository>,
        clock: Arc<dyn Clock>,
        constraints: BookingConstraints,
    ) -> Self {
        Self {
            bookings,
            resources,
            availability: SlotAvailabilityChecker,
            clock,
            constraints,
        }
    }
}

#[async_trait]
impl CreateBooking for CreateBookingHandler {
    async fn handle(&self, command: CreateBookingCommand) -> UseCaseResult<BookingResult> {
        let now = self.clock.now();

        let resource_id = ResourceId::parse(&command.resource_id)?;
        let attendee_id = AttendeeId::parse(&command.attendee_id)?;

        let slot = TimeSlot::new(
            parse_flexible_instant(&command.starts_at)?,
            parse_flexible_instant(&command.ends_at)?,
        )?;

        let resource = self
            .resources
            .of_id(&resource_id)
            .await?
            .ok_or_else(|| UseCaseError::ResourceNotFound(resource_id.clone()))?;

        // Invariants de creation (passe, horizon, duree) : peut renvoyer une
        // erreur metier dediee, remontee telle quelle a l'adapter.
        self.constraints.assert_bookable(&slot, now)?;

        let existing = self.bookings.overlapping(&resource_id, &slot).await?;
        let is_available = self.availability.is_available(&resource, &slot, &existing);

        if !is_available && !command.join_waitlist_if_full {
            return Err(DomainError::ResourceFull { resource_id, slot }.into());
        }

        let booking = Booking::request(
            BookingId::generate(),
            resource_id,
            attendee_id,
            slot,
            now,
            !is_available,
        );

        self.bookings.save(&booking).await?;

        Ok(BookingResult::from(&booking))
    }
}
