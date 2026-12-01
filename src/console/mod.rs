//! Les adapters ENTRANTS console.
//!
//! Ils appellent exactement les memes ports entrants que les handlers HTTP, et
//! c'est la demonstration qui compte dans ce POC : `booking:create` cree une
//! reservation sans qu'une seule ligne de code HTTP soit chargee, et
//! `booking:expire-pending` fait tourner un use case que l'interface
//! n'expose pas du tout.

mod create_booking;
mod expire_pending;

use laravel::schedule::{self, Schedule};

/// Le planificateur remplace le conteneur `scheduler` des docker-compose des
/// autres versions du POC, et la boucle `time.Ticker` de la version Go : un
/// seul binaire, `laravel schedule:work`, qui declenche la commande.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("booking:expire-pending")
        .every_five_minutes()
        .without_overlapping();
}
