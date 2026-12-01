//! Les use cases du contexte Reservation.
//!
//! Cette couche ORCHESTRE le domaine, elle ne contient aucune regle metier :
//! elle lit le temps par le port `Clock`, delegue la validite d'un creneau a
//! `BookingConstraints`, la disponibilite a `SlotAvailabilityChecker`, et
//! persiste par le port `BookingRepository`.
//!
//! Son `Cargo.toml` ne depend que de `booking-domain` : comme pour le domaine,
//! c'est le graphe de crates qui interdit d'ecrire ici `use laravel::...`.
//!
//! Les PORTS ENTRANTS (`CreateBooking`, `ConfirmBooking`, ...) sont declares
//! ici et non dans le domaine, contrairement aux versions Go et Symfony. La
//! raison est le typage : la signature d'un port entrant nomme son type
//! d'erreur (`UseCaseError`, qui connait « reservation introuvable »), et cette
//! erreur appartient a l'orchestration, pas au metier. En Go (`error`) et en
//! PHP (exceptions non declarees) la question ne se pose pas.

mod cancel;
mod commands;
mod confirm;
mod create;
mod errors;
mod expire;
mod ports;
mod promote;
mod results;
mod support;

pub mod testing;

pub use cancel::CancelBookingHandler;
pub use commands::{CancelBookingCommand, ConfirmBookingCommand, CreateBookingCommand, PromoteFromWaitlistCommand};
pub use confirm::ConfirmBookingHandler;
pub use create::CreateBookingHandler;
pub use errors::{UseCaseError, UseCaseResult};
pub use expire::ExpirePendingBookingsHandler;
pub use ports::{CancelBooking, ConfirmBooking, CreateBooking, ExpirePendingBookings, PromoteFromWaitlist};
pub use promote::PromoteFromWaitlistHandler;
pub use results::{BookingResult, CancellationResult, ExpirationResult, PromotionResult};
