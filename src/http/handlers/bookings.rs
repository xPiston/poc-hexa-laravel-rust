pub mod cancellations;
pub mod confirmations;

use booking_application::{CreateBooking, CreateBookingCommand, UseCaseError};
use booking_domain::{AttendeeId, BookingId, BookingRepository, ResourceRepository};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::toasts::{self, Level};
use crate::http::{domain_errors, presenter};
use crate::models::User;

/// Le formulaire de reservation.
///
/// La validation faite ici est TECHNIQUE uniquement : presence, format d'UUID,
/// format de date. Les regles METIER (passe, horizon, duree, disponibilite)
/// restent dans le domaine, et c'est delibere : les dupliquer en annotations
/// donnerait deux verites a maintenir, dont une seule serait couverte par la
/// suite de tests du domaine.
#[laravel::input]
#[validate(authenticated)]
pub struct NewBooking {
    #[validate(required, uuid(4))]
    pub resource_id: String,
    #[validate(required, date_format("%Y-%m-%dT%H:%M:%S"))]
    pub starts_at: String,
    #[validate(required, date_format("%Y-%m-%dT%H:%M:%S"))]
    pub ends_at: String,
    #[serde(default)]
    pub join_waitlist: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    bookings: Inject<dyn BookingRepository>,
    resources: Inject<dyn ResourceRepository>,
) -> laravel::Result<Page> {
    let attendee_id = AttendeeId::parse(&user.attendee_id)?;

    let mine = bookings.for_attendee(&attendee_id).await?;
    let catalogue = resources.all().await?;

    Ok(inertia::render(
        "Bookings",
        props! {
            bookings => presenter::bookings(&mine),
            resources => presenter::resources(&catalogue),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    create: Inject<dyn CreateBooking>,
    Valid(input): Valid<NewBooking>,
) -> laravel::Result<Redirect> {
    let result = create
        .handle(CreateBookingCommand {
            resource_id: input.resource_id.clone(),
            attendee_id: user.attendee_id.clone(),
            starts_at: input.starts_at.clone(),
            ends_at: input.ends_at.clone(),
            join_waitlist_if_full: input.join_waitlist,
        })
        .await;

    match result {
        Ok(booking) => {
            let message = if booking.waitlisted {
                "Ajouté à la liste d'attente — vous serez notifié si une place se libère."
            } else {
                "Réservation créée (en attente de confirmation)."
            };
            toasts::flash(Level::Success, message)?;

            Ok(Redirect::back())
        }

        // La ressource est complete : le seul echec metier que l'interface
        // transforme en PROPOSITION. On renvoie le creneau demande pour que la
        // page rouvre sa boite de dialogue en mode liste d'attente, exactement
        // comme le faisait le 409 de la version REST.
        Err(error) if domain_errors::is_resource_full(&error) => {
            inertia::flash(
                "waitlist_offer",
                json!({
                    "resource_id": input.resource_id,
                    "starts_at": input.starts_at,
                    "ends_at": input.ends_at,
                }),
            )?;

            Ok(Redirect::back())
        }

        Err(error) => expected_or_fail(error),
    }
}

/// Un echec metier attendu devient un message a lire ; une panne remonte au
/// gestionnaire d'erreurs de Laravel, qui la journalise et n'en montre rien a
/// l'utilisateur.
pub(crate) fn expected_or_fail(error: UseCaseError) -> laravel::Result<Redirect> {
    if domain_errors::is_expected(&error) {
        // Le message technique part dans les journaux, le message lisible part
        // a l'ecran. Les deux disent la meme chose a deux lecteurs differents.
        tracing::info!(error = %error, "une regle metier a refuse la demande");

        toasts::flash(Level::Error, domain_errors::message_for_user(&error))?;

        return Ok(Redirect::back());
    }

    Err(domain_errors::into_http(error))
}

/// Verifie que la reservation appartient bien a l'utilisateur connecte, et
/// renvoie 404 sinon.
///
/// Les versions Go, Symfony et Quarkus du POC ne le font PAS : n'importe quel
/// compte connecte peut y confirmer ou annuler la reservation d'un autre en
/// connaissant son identifiant. C'est un trou, et il est bouche ici. 404 et
/// non 403, pour qu'un identifiant qui n'est pas le votre ne confirme meme pas
/// qu'il existe.
pub(crate) async fn assert_mine(
    bookings: &dyn BookingRepository,
    user: &User,
    booking_id: &str,
) -> laravel::Result<()> {
    let id = BookingId::parse(booking_id)?;

    let Some(booking) = bookings.of_id(&id).await? else {
        laravel::abort!(404);
    };

    if booking.attendee_id().as_str() != user.attendee_id {
        laravel::abort!(404);
    }

    Ok(())
}
