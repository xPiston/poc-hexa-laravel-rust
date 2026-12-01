//! Les modeles Laravel.
//!
//! Ce sont des DETAILS DE PERSISTANCE, pas le domaine. L'ORM de Laravel est un
//! active record : un modele sait lire et ecrire sa propre table, ce qui est
//! exactement ce qu'un agregat de domaine ne doit pas savoir faire. Les deux
//! coexistent donc, et `src/infrastructure/persistence` fait la traduction —
//! comme les entites Doctrine `BookingRecord`/`ResourceRecord` et leur
//! `BookingMapper` dans la version Symfony.
//!
//! D'ou le suffixe `Record` : `BookingRecord` est une LIGNE, `Booking` (dans
//! `booking-domain`) est un AGREGAT. Les confondre serait precisement l'erreur
//! que ce POC existe pour eviter.

mod booking_record;
mod resource_record;
mod user;

pub use booking_record::BookingRecord;
pub use resource_record::ResourceRecord;
pub use user::{User, UserFactory};
