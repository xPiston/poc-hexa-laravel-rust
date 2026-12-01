use async_trait::async_trait;
use booking_domain::{
    AttendeeId, Booking, BookingId, BookingRepository, BookingStatus, Instant, PortError, PortResult, ResourceId,
    TimeSlot,
};
use laravel::model::create;

use super::mapper::{to_booking, to_bookings};
use crate::models::BookingRecord;

/// L'implementation PostgreSQL du port `BookingRepository`, par l'ORM de
/// Laravel.
///
/// L'adapter est SANS ETAT : il n'a ni pool ni connexion en champ, parce que
/// l'ORM de Laravel les resout lui-meme dans le contexte applicatif. C'est la
/// difference la plus nette avec la version Go, ou le depot recoit un
/// `*pgxpool.Pool` par constructeur. Pour le domaine, c'est invisible : il voit
/// un `Arc<dyn BookingRepository>` dans les deux cas.
pub struct RecordBookingRepository;

#[async_trait]
impl BookingRepository for RecordBookingRepository {
    /// Un upsert sur l'identifiant : le domaine ne distingue pas creation et
    /// mise a jour, il dit « voici l'etat de cet agregat ».
    async fn save(&self, booking: &Booking) -> PortResult<()> {
        BookingRecord::update_or_create(
            BookingRecord::id.eq(booking.id().as_str()),
            create!(BookingRecord {
                resource_id: booking.resource_id().as_str(),
                attendee_id: booking.attendee_id().as_str(),
                starts_at: booking.slot().start,
                ends_at: booking.slot().end,
                status: booking.status().as_str(),
                waitlisted: booking.is_waitlisted(),
                requested_at: booking.requested_at(),
                ..
            }),
        )
        .await
        .map_err(PortError::new)?;

        Ok(())
    }

    async fn of_id(&self, id: &BookingId) -> PortResult<Option<Booking>> {
        let record = BookingRecord::find(id.as_str()).await.map_err(PortError::new)?;

        record.map(to_booking).transpose()
    }

    async fn overlapping(&self, resource_id: &ResourceId, slot: &TimeSlot) -> PortResult<Vec<Booking>> {
        // Le chevauchement demi-ouvert du domaine, traduit en SQL : on garde
        // ici la MEME convention que `TimeSlot::overlaps`, sinon deux creneaux
        // qui se touchent seraient libres en memoire et occupes en base.
        let records = BookingRecord::query()
            .filter(
                BookingRecord::resource_id.eq(resource_id.as_str())
                    & BookingRecord::starts_at.lt(slot.end)
                    & BookingRecord::ends_at.gt(slot.start),
            )
            .get()
            .await
            .map_err(PortError::new)?;

        to_bookings(records)
    }

    async fn confirmed_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>> {
        let records = BookingRecord::query()
            .filter(
                BookingRecord::resource_id.eq(resource_id.as_str())
                    & BookingRecord::status.eq(BookingStatus::Confirmed.as_str()),
            )
            .get()
            .await
            .map_err(PortError::new)?;

        to_bookings(records)
    }

    async fn waitlisted_for_resource(&self, resource_id: &ResourceId) -> PortResult<Vec<Booking>> {
        let records = BookingRecord::query()
            .filter(
                BookingRecord::resource_id.eq(resource_id.as_str())
                    & BookingRecord::waitlisted.eq(true)
                    & BookingRecord::status.eq(BookingStatus::Pending.as_str()),
            )
            .order_by(BookingRecord::requested_at)
            .get()
            .await
            .map_err(PortError::new)?;

        to_bookings(records)
    }

    async fn pending_requested_before(&self, threshold: Instant) -> PortResult<Vec<Booking>> {
        let records = BookingRecord::query()
            .filter(
                BookingRecord::status.eq(BookingStatus::Pending.as_str()) & BookingRecord::requested_at.le(threshold),
            )
            .order_by(BookingRecord::requested_at)
            .get()
            .await
            .map_err(PortError::new)?;

        to_bookings(records)
    }

    async fn for_attendee(&self, attendee_id: &AttendeeId) -> PortResult<Vec<Booking>> {
        let records = BookingRecord::query()
            .filter(BookingRecord::attendee_id.eq(attendee_id.as_str()))
            .order_by(BookingRecord::starts_at)
            .get()
            .await
            .map_err(PortError::new)?;

        to_bookings(records)
    }
}
