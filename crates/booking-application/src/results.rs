//! Les resultats neutres des use cases.
//!
//! On expose des scalaires (et non l'entite `Booking`) pour que la couche de
//! presentation ne depende JAMAIS de l'agregat interne.

use booking_domain::Booking;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookingResult {
    pub booking_id: String,
    pub status: String,
    pub waitlisted: bool,
}

impl From<&Booking> for BookingResult {
    fn from(booking: &Booking) -> Self {
        Self {
            booking_id: booking.id().to_string(),
            status: booking.status().as_str().to_owned(),
            waitlisted: booking.is_waitlisted(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancellationResult {
    pub booking_id: String,
    pub status: String,
    pub penalty_applied: bool,
    pub promoted_booking_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpirationResult {
    pub expired_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PromotionResult {
    pub promoted_booking_id: Option<String>,
}

impl PromotionResult {
    pub fn somebody_was_promoted(&self) -> bool {
        self.promoted_booking_id.is_some()
    }
}
