//! Domaine metier du contexte Reservation.
//!
//! Ce crate est le coeur de l'hexagone. Il ne depend NI de Laravel, NI d'une
//! base de donnees, NI d'un serveur HTTP : regardez son `Cargo.toml`, il n'y a
//! pas de ligne `laravel-rust`. C'est la difference la plus visible avec les
//! versions Symfony et Adonis du meme POC, qui font respecter la meme regle
//! avec un outil tiers (deptrac, dependency-cruiser) : ici c'est le graphe de
//! crates qui l'impose, et donc le compilateur. Un `use laravel::...` dans ce
//! dossier ne compile pas.
//!
//! On y trouve :
//!   - les entites et value objects (`Booking`, `Resource`, `TimeSlot`, les
//!     identifiants, `BookingStatus`) ;
//!   - les services de domaine (`SlotAvailabilityChecker`,
//!     `WaitlistPromotionService`) : la logique qui n'appartient a aucune
//!     entite en particulier ;
//!   - les erreurs metier (`DomainError`) ;
//!   - les PORTS SORTANTS (`BookingRepository`, `ResourceRepository`, `Clock`,
//!     `Notifier`), exprimes dans le vocabulaire du domaine.
//!
//! Les ports ENTRANTS et les use cases vivent dans `booking-application`.

mod availability;
mod booking;
mod cancellation_policy;
mod constraints;
mod errors;
mod id;
mod ports;
mod resource;
mod status;
mod time_slot;
mod waitlist;

pub use availability::SlotAvailabilityChecker;
pub use booking::Booking;
pub use cancellation_policy::CancellationPolicy;
pub use constraints::BookingConstraints;
pub use errors::{DomainError, PortError, PortResult};
pub use id::{AttendeeId, BookingId, ResourceId};
pub use ports::{BookingRepository, Clock, Notifier, ResourceRepository};
pub use resource::Resource;
pub use status::BookingStatus;
pub use time_slot::TimeSlot;
pub use waitlist::WaitlistPromotionService;

/// Le type instant du domaine.
///
/// La stdlib Rust n'a pas de type calendaire : il faut une bibliotheque de
/// dates, et c'est la seule dependance que le domaine ne pouvait pas eviter.
/// `laravel::time::Timestamp` est un re-export de ce meme type, donc l'adapter
/// de persistance n'a aucune conversion a faire — sans que le domaine ait a
/// connaitre Laravel pour autant.
pub type Instant = jiff::Timestamp;

/// Les dates et heures « civiles » (sans fuseau), dont la couche application a
/// besoin pour lire une date saisie par un humain avant de la ramener a un
/// `Instant`. Re-exporte ici pour que le domaine reste la seule porte d'entree
/// du vocabulaire temporel.
pub use jiff::civil;
