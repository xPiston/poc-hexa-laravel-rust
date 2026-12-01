use async_trait::async_trait;
use booking_domain::{Booking, Notifier, PortError, PortResult};
use laravel::mail::{self, Message};
use laravel::time::Dates;

use crate::models::User;

/// L'implementation du port `Notifier` : un email.
///
/// Le domaine ne transporte qu'un `AttendeeId` opaque — il ne sait pas qu'un
/// participant a une adresse email. C'est donc ici, et seulement ici, qu'on
/// retrouve le compte derriere l'identifiant. La version Go fabrique une
/// adresse de demonstration faute de pouvoir faire cette jointure depuis son
/// adapter ; on la fait pour de vrai.
///
/// Un participant sans compte applicatif n'est pas une erreur : on journalise
/// et on continue. Rater une notification ne doit pas faire echouer
/// l'annulation qui l'a declenchee.
pub struct MailNotifier;

impl MailNotifier {
    async fn recipient(booking: &Booking) -> PortResult<Option<User>> {
        User::first_where(User::attendee_id.eq(booking.attendee_id().as_str()))
            .await
            .map_err(PortError::new)
    }

    async fn send(booking: &Booking, subject: &str, body: String) -> PortResult<()> {
        let Some(user) = Self::recipient(booking).await? else {
            tracing::warn!(
                booking.id = %booking.id(),
                attendee.id = %booking.attendee_id(),
                "aucun compte derriere ce participant : notification abandonnee"
            );

            return Ok(());
        };

        mail::to(&user.email)
            .send(Message::new().subject(subject).text(body))
            .await
            .map_err(PortError::new)?;

        Ok(())
    }

    fn slot_in_words(booking: &Booking) -> String {
        booking.slot().start.format("%d/%m/%Y a %H:%M").to_string()
    }
}

#[async_trait]
impl Notifier for MailNotifier {
    async fn remind_upcoming(&self, booking: &Booking) -> PortResult<()> {
        Self::send(
            booking,
            "Rappel : votre creneau approche",
            format!("Votre reservation debute le {} (UTC).", Self::slot_in_words(booking)),
        )
        .await
    }

    async fn notify_waitlist_promotion(&self, booking: &Booking) -> PortResult<()> {
        Self::send(
            booking,
            "Bonne nouvelle : votre reservation est confirmee",
            format!(
                "Une place s'est liberee : votre reservation du {} (UTC) est confirmee.",
                Self::slot_in_words(booking)
            ),
        )
        .await
    }
}
