//! Les messages d'entree des use cases.
//!
//! Volontairement en SCALAIRES (`String`, `bool`) : c'est un contrat neutre
//! que n'importe quel adapter primaire (handler HTTP, commande console) peut
//! construire sans connaitre les types du domaine. C'est le use case qui
//! traduit ces scalaires en types domaine et fait respecter les invariants.
//!
//! Concretement, `src/http/handlers/bookings.rs` remplit un
//! `CreateBookingCommand` depuis un `#[laravel::input]` valide, et
//! `src/console/create_booking.rs` le remplit depuis des arguments clap. Le
//! domaine ne voit la difference ni l'un ni l'autre.

#[derive(Debug, Clone)]
pub struct CreateBookingCommand {
    pub resource_id: String,
    pub attendee_id: String,
    pub starts_at: String,
    pub ends_at: String,
    pub join_waitlist_if_full: bool,
}

#[derive(Debug, Clone)]
pub struct ConfirmBookingCommand {
    pub booking_id: String,
}

#[derive(Debug, Clone)]
pub struct CancelBookingCommand {
    pub booking_id: String,
}

/// Demande la promotion de la liste d'attente sur une ressource, pour un
/// creneau qui vient de se liberer.
#[derive(Debug, Clone)]
pub struct PromoteFromWaitlistCommand {
    pub resource_id: String,
    pub starts_at: String,
    pub ends_at: String,
}
