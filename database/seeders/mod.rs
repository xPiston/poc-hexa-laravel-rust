//! Les donnees de demonstration.
//!
//! Les RESERVATIONS sont creees VIA LE DOMAINE (`Booking::request`, puis le
//! port `BookingRepository`), et pas par insertion brute. Une donnee de demo
//! qui ne pourrait pas naitre de l'application est une donnee qui mentira dans
//! la demo : ici, une reservation confirmee a forcement franchi la machine a
//! etats. Les ressources et les comptes, eux, sont des details
//! d'infrastructure et sont inseres directement.
//!
//! Comptes de demo (mot de passe `password`) :
//! alice@booking.test, bob@booking.test, carol@booking.test.

use booking_domain::{AttendeeId, Booking, BookingId, BookingRepository, Instant, ResourceId, TimeSlot};
use laravel::container::Inject;
use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{ToSpan, civil};

use crate::models::{ResourceRecord, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if ResourceRecord::query().exists().await? {
        tracing::info!("les donnees de demonstration sont deja en place");

        return Ok(());
    }

    let everest = resource("Salle Everest", 1).await?;
    let mont_blanc = resource("Salle Mont-Blanc", 1).await?;
    resource("Salle Kilimandjaro", 1).await?;
    resource("Espace Coworking (open space)", 4).await?;

    let alice = attendee("Alice Martin", "alice@booking.test").await?;
    let bob = attendee("Bob Durand", "bob@booking.test").await?;
    attendee("Carol Nguyen", "carol@booking.test").await?;

    let today = laravel::now().date();
    let requested_at = at(today.checked_sub(2.days())?, 8, 0)?;

    for offset in [1i64, 2, 3, 5] {
        let day = today.checked_add(offset.days())?;

        confirmed(&everest, &alice, at(day, 9, 0)?, at(day, 10, 30)?, requested_at).await?;
        confirmed(&mont_blanc, &bob, at(day, 14, 0)?, at(day, 15, 0)?, requested_at).await?;
    }

    // Le scenario liste d'attente, celui qu'on vient voir : Everest est
    // complete demain de 11 h a 12 h (Alice), et Bob attend sur le meme
    // creneau. Annuler la reservation d'Alice promeut Bob et le notifie.
    let tomorrow = today.checked_add(1.days())?;
    confirmed(
        &everest,
        &alice,
        at(tomorrow, 11, 0)?,
        at(tomorrow, 12, 0)?,
        requested_at,
    )
    .await?;
    waitlisted(&everest, &bob, at(tomorrow, 11, 0)?, at(tomorrow, 12, 0)?).await?;

    Ok(())
}

async fn resource(name: &str, capacity: i32) -> laravel::Result<ResourceId> {
    let id = ResourceId::generate();

    create!(ResourceRecord {
        id: id.as_str(),
        name,
        capacity
    })
    .await?;

    Ok(id)
}

async fn attendee(name: &str, email: &str) -> laravel::Result<AttendeeId> {
    let attendee_id = AttendeeId::generate();

    create!(User {
        name,
        email,
        password: "password",
        email_verified_at: laravel::now(),
        attendee_id: attendee_id.as_str(),
    })
    .await?;

    Ok(attendee_id)
}

async fn confirmed(
    resource_id: &ResourceId,
    attendee_id: &AttendeeId,
    start: Instant,
    end: Instant,
    requested_at: Instant,
) -> laravel::Result<()> {
    let mut booking = Booking::request(
        BookingId::generate(),
        resource_id.clone(),
        attendee_id.clone(),
        TimeSlot::new(start, end)?,
        requested_at,
        false,
    );
    booking.confirm()?;

    Ok(bookings().await?.save(&booking).await?)
}

async fn waitlisted(
    resource_id: &ResourceId,
    attendee_id: &AttendeeId,
    start: Instant,
    end: Instant,
) -> laravel::Result<()> {
    // Demandee a l'instant, pour que `booking:expire-pending` ne la balaie pas
    // avant qu'on ait eu le temps de regarder la demo.
    let booking = Booking::request(
        BookingId::generate(),
        resource_id.clone(),
        attendee_id.clone(),
        TimeSlot::new(start, end)?,
        laravel::now().timestamp(),
        true,
    );

    Ok(bookings().await?.save(&booking).await?)
}

/// Le port sortant, resolu depuis le conteneur. Un seeder n'a pas
/// d'arguments ou glisser un `Inject`, donc on le demande a la main.
async fn bookings() -> laravel::Result<Inject<dyn BookingRepository>> {
    laravel::resolve::<dyn BookingRepository>().await
}

fn at(date: civil::Date, hour: i8, minute: i8) -> laravel::Result<Instant> {
    Ok(date.at(hour, minute, 0, 0).in_tz("UTC")?.timestamp())
}
