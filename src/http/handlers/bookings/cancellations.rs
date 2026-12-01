use booking_application::{CancelBooking, CancelBookingCommand};
use booking_domain::BookingRepository;
use laravel::prelude::*;

use super::{assert_mine, expected_or_fail};
use crate::http::toasts::{self, Level};
use crate::models::User;

/// L'annulation d'une reservation.
///
/// Le use case fait DEUX choses derriere cet appel : il annule (avec ou sans
/// penalite selon la politique), puis il promeut automatiquement la premiere
/// personne en liste d'attente. Le handler n'en sait rien : il lit le resultat
/// et choisit les messages a afficher.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    cancel: Inject<dyn CancelBooking>,
    bookings: Inject<dyn BookingRepository>,
    Params(booking_id): Params<String>,
) -> laravel::Result<Redirect> {
    assert_mine(&*bookings, &user, &booking_id).await?;

    match cancel.handle(CancelBookingCommand { booking_id }).await {
        Ok(cancellation) => {
            let mut messages = Vec::new();

            if cancellation.penalty_applied {
                messages.push((
                    Level::Warning,
                    "Annulée avec pénalité (moins de 24 h avant le créneau).".to_owned(),
                ));
            } else {
                messages.push((Level::Success, "Réservation annulée.".to_owned()));
            }

            if cancellation.promoted_booking_id.is_some() {
                messages.push((
                    Level::Info,
                    "Une personne en liste d'attente a été promue et notifiée.".to_owned(),
                ));
            }

            toasts::flash_all(&messages)?;

            Ok(Redirect::back())
        }
        Err(error) => expected_or_fail(error),
    }
}
