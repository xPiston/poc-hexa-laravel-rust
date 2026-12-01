use std::sync::Arc;

use async_trait::async_trait;
use booking_domain::{BookingRepository, Notifier, ResourceId, ResourceRepository, TimeSlot, WaitlistPromotionService};

use crate::commands::PromoteFromWaitlistCommand;
use crate::errors::{UseCaseError, UseCaseResult};
use crate::ports::PromoteFromWaitlist;
use crate::results::PromotionResult;
use crate::support::parse_flexible_instant;

/// Orchestre le service de domaine `WaitlistPromotionService` (qui, lui, est
/// pur et ne fait aucun effet de bord) puis realise les effets de bord
/// techniques : persistance de la reservation promue, puis notification via le
/// port `Notifier`.
///
/// Sert a la fois de use case autonome ET d'etape declenchee par
/// `CancelBookingHandler`.
pub struct PromoteFromWaitlistHandler {
    bookings: Arc<dyn BookingRepository>,
    resources: Arc<dyn ResourceRepository>,
    promotion: WaitlistPromotionService,
    notifier: Arc<dyn Notifier>,
}

impl PromoteFromWaitlistHandler {
    pub fn new(
        bookings: Arc<dyn BookingRepository>,
        resources: Arc<dyn ResourceRepository>,
        notifier: Arc<dyn Notifier>,
    ) -> Self {
        Self {
            bookings,
            resources,
            promotion: WaitlistPromotionService::default(),
            notifier,
        }
    }
}

#[async_trait]
impl PromoteFromWaitlist for PromoteFromWaitlistHandler {
    async fn handle(&self, command: PromoteFromWaitlistCommand) -> UseCaseResult<PromotionResult> {
        let resource_id = ResourceId::parse(&command.resource_id)?;

        let freed_slot = TimeSlot::new(
            parse_flexible_instant(&command.starts_at)?,
            parse_flexible_instant(&command.ends_at)?,
        )?;

        let resource = self
            .resources
            .of_id(&resource_id)
            .await?
            .ok_or_else(|| UseCaseError::ResourceNotFound(resource_id.clone()))?;

        let confirmed = self.bookings.confirmed_for_resource(&resource_id).await?;
        let waitlisted = self.bookings.waitlisted_for_resource(&resource_id).await?;

        let Some(promoted) = self
            .promotion
            .promote_next(&resource, &freed_slot, &confirmed, waitlisted)?
        else {
            return Ok(PromotionResult::default());
        };

        self.bookings.save(&promoted).await?;
        self.notifier.notify_waitlist_promotion(&promoted).await?;

        Ok(PromotionResult {
            promoted_booking_id: Some(promoted.id().to_string()),
        })
    }
}
