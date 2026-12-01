use booking_application::{ConfirmBooking, ConfirmBookingCommand};
use booking_domain::BookingRepository;
use laravel::prelude::*;

use super::{assert_mine, expected_or_fail};
use crate::http::toasts::{self, Level};
use crate::models::User;

/// La confirmation d'une reservation, traitee comme une sous-ressource plutot
/// qu'en ajoutant un verbe `confirm` au module `bookings` : c'est la
/// convention de Laravel for Rust, et elle garde chaque module reduit aux sept
/// actions CRUD.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    confirm: Inject<dyn ConfirmBooking>,
    bookings: Inject<dyn BookingRepository>,
    Params(booking_id): Params<String>,
) -> laravel::Result<Redirect> {
    assert_mine(&*bookings, &user, &booking_id).await?;

    match confirm.handle(ConfirmBookingCommand { booking_id }).await {
        Ok(_) => {
            toasts::flash(Level::Success, "Réservation confirmée.")?;

            Ok(Redirect::back())
        }
        Err(error) => expected_or_fail(error),
    }
}
