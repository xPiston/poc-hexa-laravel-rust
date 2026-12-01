use std::sync::Arc;

use async_trait::async_trait;
use booking_domain::{BookingId, BookingRepository, BookingStatus, CancellationPolicy, Clock};

use crate::commands::{CancelBookingCommand, PromoteFromWaitlistCommand};
use crate::errors::{UseCaseError, UseCaseResult};
use crate::ports::{CancelBooking, PromoteFromWaitlist};
use crate::results::CancellationResult;

/// Compose un autre use case : apres une annulation reussie, il declenche
/// automatiquement la promotion de la liste d'attente via le PORT ENTRANT
/// `PromoteFromWaitlist` (et non le handler concret) -> les use cases se
/// composent par leurs traits, exactement comme les adapters.
pub struct CancelBookingHandler {
    bookings: Arc<dyn BookingRepository>,
    promote_from_waitlist: Arc<dyn PromoteFromWaitlist>,
    clock: Arc<dyn Clock>,
    policy: CancellationPolicy,
}

impl CancelBookingHandler {
    pub fn new(
        bookings: Arc<dyn BookingRepository>,
        promote_from_waitlist: Arc<dyn PromoteFromWaitlist>,
        clock: Arc<dyn Clock>,
        policy: CancellationPolicy,
    ) -> Self {
        Self {
            bookings,
            promote_from_waitlist,
            clock,
            policy,
        }
    }
}

#[async_trait]
impl CancelBooking for CancelBookingHandler {
    async fn handle(&self, command: CancelBookingCommand) -> UseCaseResult<CancellationResult> {
        let now = self.clock.now();

        let booking_id = BookingId::parse(&command.booking_id)?;

        let mut booking = self
            .bookings
            .of_id(&booking_id)
            .await?
            .ok_or_else(|| UseCaseError::BookingNotFound(booking_id.clone()))?;

        // Peut renvoyer CannotCancelBooking / InvalidBookingTransition.
        booking.cancel(&self.policy, now)?;
        self.bookings.save(&booking).await?;

        // Une place vient de se liberer -> tentative de promotion automatique.
        let promotion = self
            .promote_from_waitlist
            .handle(PromoteFromWaitlistCommand {
                resource_id: booking.resource_id().to_string(),
                starts_at: booking.slot().start.to_string(),
                ends_at: booking.slot().end.to_string(),
            })
            .await?;

        Ok(CancellationResult {
            booking_id: booking.id().to_string(),
            status: booking.status().as_str().to_owned(),
            penalty_applied: booking.status() == BookingStatus::CancelledWithPenalty,
            promoted_booking_id: promotion.promoted_booking_id,
        })
    }
}
