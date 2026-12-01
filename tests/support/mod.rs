// Chaque fichier de tests est un binaire a part et n'utilise qu'une partie du
// decor : sans ca, Cargo signale comme mort ce qui sert ailleurs.
#![allow(dead_code)]

//! Le decor des tests d'acceptation.
//!
//! Les RESERVATIONS sont posees par le port `BookingRepository`, donc par le
//! meme chemin que la production, et pas par un `INSERT` ecrit a la main : un
//! test qui fabrique une ligne impossible teste quelque chose qui n'arrivera
//! jamais.

use booking_domain::{AttendeeId, Booking, BookingId, BookingRepository, Instant, ResourceId, TimeSlot};
use laravel::model::create;
use laravel::time::ToSpan;

use app::models::{ResourceRecord, User};

/// Un compte applicatif, avec son identite de participant cote domaine.
pub async fn attendee(name: &str, email: &str) -> laravel::Result<User> {
    create!(User {
        name,
        email,
        password: "password",
        email_verified_at: laravel::now(),
        attendee_id: AttendeeId::generate().as_str(),
    })
    .await
}

pub async fn room(name: &str, capacity: i32) -> laravel::Result<ResourceId> {
    let id = ResourceId::generate();

    create!(ResourceRecord {
        id: id.as_str(),
        name,
        capacity
    })
    .await?;

    Ok(id)
}

/// Un instant a `hours` heures d'ici. Les creneaux des tests sont toujours
/// dans le futur, sinon la regle « pas de reservation dans le passe »
/// repondrait avant celle qu'on veut eprouver.
pub fn in_hours(hours: i64) -> Instant {
    laravel::now()
        .checked_add(hours.hours())
        .expect("instant hors bornes")
        .timestamp()
}

/// Le format que le formulaire envoie : une date naive, lue en UTC.
pub fn form_instant(at: Instant) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S").to_string()
}

pub async fn confirmed(resource: &ResourceId, user: &User, start: Instant, end: Instant) -> laravel::Result<BookingId> {
    let mut booking = request(resource, user, start, end, false)?;
    booking.confirm()?;

    save(booking).await
}

pub async fn waiting(resource: &ResourceId, user: &User, start: Instant, end: Instant) -> laravel::Result<BookingId> {
    save(request(resource, user, start, end, true)?).await
}

pub async fn pending(resource: &ResourceId, user: &User, start: Instant, end: Instant) -> laravel::Result<BookingId> {
    save(request(resource, user, start, end, false)?).await
}

fn request(
    resource: &ResourceId,
    user: &User,
    start: Instant,
    end: Instant,
    waitlisted: bool,
) -> laravel::Result<Booking> {
    Ok(Booking::request(
        BookingId::generate(),
        resource.clone(),
        AttendeeId::parse(&user.attendee_id)?,
        TimeSlot::new(start, end)?,
        laravel::now().timestamp(),
        waitlisted,
    ))
}

async fn save(booking: Booking) -> laravel::Result<BookingId> {
    let repository = laravel::resolve::<dyn BookingRepository>().await?;
    repository.save(&booking).await?;

    Ok(booking.id().clone())
}
