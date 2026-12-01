use booking_application::ExpirePendingBookings;
use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::http::domain_errors;

/// Expire les reservations restees en attente de confirmation.
///
/// Un use case sans interface : aucune page ne l'expose, et pourtant c'est lui
/// qui garantit qu'un « hold » abandonne ne bloque pas un creneau pour
/// toujours. Il recoit son port entrant par `Inject` comme un handler HTTP.
#[command("booking:expire-pending")]
pub async fn expire_pending(expire: Inject<dyn ExpirePendingBookings>, console: &mut Console) -> laravel::Result<()> {
    let result = expire.handle().await.map_err(domain_errors::into_http)?;

    match result.expired_count {
        0 => console.info("Aucune reservation a expirer."),
        count => console.success(format!("{count} reservation(s) expiree(s).")),
    }

    Ok(())
}
