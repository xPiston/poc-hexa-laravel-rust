use booking_domain::{
    AttendeeId, Booking, BookingId, BookingStatus, PortError, PortResult, Resource, ResourceId, TimeSlot,
};

use crate::models::{BookingRecord, ResourceRecord};

/// La traduction ligne <-> agregat, dans les deux sens.
///
/// C'est l'equivalent du `BookingMapper` de la version Symfony, et c'est le
/// seul fichier du projet qui connait a la fois `BookingRecord` et `Booking`.
/// Il est volontairement SEVERE : une ligne dont le statut est inconnu ou dont
/// `ends_at <= starts_at` ne donne pas un agregat approximatif, elle donne une
/// erreur de port. Un agregat invalide en memoire est pire qu'une requete qui
/// echoue.
pub fn to_booking(record: BookingRecord) -> PortResult<Booking> {
    let slot = TimeSlot::new(record.starts_at, record.ends_at).map_err(PortError::new)?;

    let status = BookingStatus::parse(&record.status).ok_or_else(|| {
        PortError::message(format!(
            "la reservation {} porte le statut inconnu {:?}",
            record.id, record.status
        ))
    })?;

    Ok(Booking::reconstitute(
        BookingId::parse(&record.id).map_err(PortError::new)?,
        ResourceId::parse(&record.resource_id).map_err(PortError::new)?,
        AttendeeId::parse(&record.attendee_id).map_err(PortError::new)?,
        slot,
        status,
        record.waitlisted,
        record.requested_at,
    ))
}

pub fn to_bookings(records: Vec<BookingRecord>) -> PortResult<Vec<Booking>> {
    records.into_iter().map(to_booking).collect()
}

pub fn to_resource(record: ResourceRecord) -> PortResult<Resource> {
    let capacity = u32::try_from(record.capacity).map_err(|_| {
        PortError::message(format!(
            "la ressource {} porte une capacite negative ({})",
            record.id, record.capacity
        ))
    })?;

    Resource::new(
        ResourceId::parse(&record.id).map_err(PortError::new)?,
        &record.name,
        capacity,
    )
    .map_err(PortError::new)
}

pub fn to_resources(records: Vec<ResourceRecord>) -> PortResult<Vec<Resource>> {
    records.into_iter().map(to_resource).collect()
}
