use async_trait::async_trait;

use crate::commands::{CancelBookingCommand, ConfirmBookingCommand, CreateBookingCommand, PromoteFromWaitlistCommand};
use crate::errors::UseCaseResult;
use crate::results::{BookingResult, CancellationResult, ExpirationResult, PromotionResult};

// Les PORTS ENTRANTS (driving ports) : un port par use case.
//
// Les adapters primaires (handler HTTP, commande console) dependent de CES
// traits, jamais des handlers concrets. Le branchement trait -> implementation
// se fait dans la composition root (`src/app.rs`), et les handlers recoivent
// leur use case par `Inject<dyn CreateBooking>` : exactement le role du
// `config/services.yaml` de la version Symfony. On peut donc remplacer
// l'implementation sans toucher aux adapters.

#[async_trait]
pub trait CreateBooking: Send + Sync {
    async fn handle(&self, command: CreateBookingCommand) -> UseCaseResult<BookingResult>;
}

#[async_trait]
pub trait ConfirmBooking: Send + Sync {
    async fn handle(&self, command: ConfirmBookingCommand) -> UseCaseResult<BookingResult>;
}

#[async_trait]
pub trait CancelBooking: Send + Sync {
    async fn handle(&self, command: CancelBookingCommand) -> UseCaseResult<CancellationResult>;
}

/// Declenche par un adapter HTTP ET par `CancelBookingHandler` : les use cases
/// se composent par leurs traits, exactement comme les adapters.
#[async_trait]
pub trait PromoteFromWaitlist: Send + Sync {
    async fn handle(&self, command: PromoteFromWaitlistCommand) -> UseCaseResult<PromotionResult>;
}

/// Declenche par un adapter secondaire non-HTTP : la commande console
/// `booking:expire-pending`, planifiee par le scheduler. Meme use case,
/// adapter different : demonstration « un use case, plusieurs adapters
/// entrants ».
#[async_trait]
pub trait ExpirePendingBookings: Send + Sync {
    async fn handle(&self) -> UseCaseResult<ExpirationResult>;
}
