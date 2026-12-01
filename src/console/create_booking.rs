use booking_application::{CreateBooking, CreateBookingCommand};
use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::http::domain_errors;

/// Cree une reservation sans passer par l'interface.
///
/// La commande construit la MEME `CreateBookingCommand` que le handler HTTP et
/// appelle le MEME port entrant. Rien n'est partage entre les deux adapters :
/// c'est le use case qui est partage. Supprimer tout `src/http` laisserait
/// cette commande fonctionnelle.
#[command("booking:create")]
pub async fn create_booking(
    /// L'identifiant de la ressource a reserver.
    resource_id: String,
    /// L'identifiant du participant (colonne `attendee_id` de `users`).
    attendee_id: String,
    /// Le debut du creneau, par exemple 2026-12-08T09:00:00.
    starts_at: String,
    /// La fin du creneau.
    ends_at: String,
    /// Entrer en liste d'attente si la ressource est complete.
    #[arg(long)]
    join_waitlist: bool,
    create: Inject<dyn CreateBooking>,
    console: &mut Console,
) -> laravel::Result<()> {
    let result = create
        .handle(CreateBookingCommand {
            resource_id,
            attendee_id,
            starts_at,
            ends_at,
            join_waitlist_if_full: join_waitlist,
        })
        .await
        .map_err(domain_errors::into_http)?;

    console.success(format!(
        "Reservation {} creee ({}{}).",
        result.booking_id,
        result.status,
        if result.waitlisted { ", en liste d'attente" } else { "" }
    ));

    Ok(())
}
