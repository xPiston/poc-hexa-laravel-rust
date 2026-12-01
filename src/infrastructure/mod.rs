//! Les adapters SORTANTS : les implementations des ports que le domaine
//! declare.
//!
//! C'est le seul endroit du projet ou les deux mondes se touchent : chaque
//! fichier importe a la fois `laravel::` et `booking_domain::`, et transforme
//! l'un en l'autre. Tout ce qui est en dessous (le domaine, les use cases)
//! ignore que Laravel existe ; tout ce qui est au-dessus (les handlers, les
//! commandes) ignore que PostgreSQL existe.

mod clock;
mod notify;
mod persistence;

pub use clock::FrameworkClock;
pub use notify::MailNotifier;
pub use persistence::{RecordBookingRepository, RecordResourceRepository};
