use booking_domain::{Booking, Instant, Resource};
use serde::Serialize;

/// La representation des entites de domaine envoyee aux pages Inertia.
///
/// La couche de presentation ne fait que LIRE le domaine : elle appelle des
/// accesseurs, jamais une methode qui mute. Et elle expose des scalaires, donc
/// le front ne depend pas de la forme interne de l'agregat — exactement le
/// role des API Resources de Laravel PHP, ou du `presenter.go` de la version
/// Go. Les noms de champs sont ceux des trois autres versions du POC, pour que
/// les types TypeScript soient les memes.
#[derive(Debug, Serialize)]
pub struct BookingView {
    pub id: String,
    pub resource_id: String,
    pub attendee_id: String,
    pub status: String,
    pub waitlisted: bool,
    pub starts_at: Instant,
    pub ends_at: Instant,
    pub requested_at: Instant,
}

impl From<&Booking> for BookingView {
    fn from(booking: &Booking) -> Self {
        Self {
            id: booking.id().to_string(),
            resource_id: booking.resource_id().to_string(),
            attendee_id: booking.attendee_id().to_string(),
            status: booking.status().as_str().to_owned(),
            waitlisted: booking.is_waitlisted(),
            starts_at: booking.slot().start,
            ends_at: booking.slot().end,
            requested_at: booking.requested_at(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ResourceView {
    pub id: String,
    pub name: String,
    pub capacity: u32,
}

impl From<&Resource> for ResourceView {
    fn from(resource: &Resource) -> Self {
        Self {
            id: resource.id().to_string(),
            name: resource.name().to_owned(),
            capacity: resource.capacity(),
        }
    }
}

pub fn bookings(bookings: &[Booking]) -> Vec<BookingView> {
    bookings.iter().map(BookingView::from).collect()
}

pub fn resources(resources: &[Resource]) -> Vec<ResourceView> {
    resources.iter().map(ResourceView::from).collect()
}
