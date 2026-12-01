use std::sync::Arc;

use async_trait::async_trait;
use booking_domain::{BookingConstraints, BookingRepository, Clock, Instant};

use crate::errors::UseCaseResult;
use crate::ports::ExpirePendingBookings;
use crate::results::ExpirationResult;

/// Traite la transition EN_ATTENTE -> EXPIREE.
///
/// Declenche par un adapter entrant NON-HTTP : la commande console
/// `booking:expire-pending`, planifiee par le scheduler de Laravel. Meme
/// coeur, adapter different : c'est la preuve « un use case, plusieurs
/// adapters entrants ».
pub struct ExpirePendingBookingsHandler {
    bookings: Arc<dyn BookingRepository>,
    clock: Arc<dyn Clock>,
    constraints: BookingConstraints,
}

impl ExpirePendingBookingsHandler {
    pub fn new(bookings: Arc<dyn BookingRepository>, clock: Arc<dyn Clock>, constraints: BookingConstraints) -> Self {
        Self {
            bookings,
            clock,
            constraints,
        }
    }
}

#[async_trait]
impl ExpirePendingBookings for ExpirePendingBookingsHandler {
    async fn handle(&self) -> UseCaseResult<ExpirationResult> {
        let now = self.clock.now();
        let threshold =
            Instant::from_second(now.as_second() - self.constraints.pending_expiration_minutes * 60).unwrap_or(now);

        let candidates = self.bookings.pending_requested_before(threshold).await?;

        let mut expired_count = 0;
        for mut booking in candidates {
            if booking.is_expirable(now, self.constraints.pending_expiration_minutes) {
                booking.expire()?;
                self.bookings.save(&booking).await?;
                expired_count += 1;
            }
        }

        Ok(ExpirationResult { expired_count })
    }
}
