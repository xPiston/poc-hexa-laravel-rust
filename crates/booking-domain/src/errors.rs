use crate::Instant;
use crate::id::{BookingId, ResourceId};
use crate::status::BookingStatus;
use crate::time_slot::TimeSlot;

/// Les regles metier violees.
///
/// Les versions Go et Symfony du POC ont UN TYPE par regle (neuf structs,
/// neuf exceptions) parce que leur adapter HTTP fait un switch sur le type
/// concret. En Rust l'equivalent naturel est une enumeration, et elle apporte
/// quelque chose que les deux autres n'ont pas : l'EXHAUSTIVITE. Le `match`
/// qui traduit ces erreurs en codes HTTP (`src/http/domain_errors.rs`) ne
/// compile pas si on ajoute une regle sans decider de son code. Il est donc
/// impossible d'oublier d'exposer une nouvelle regle metier.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    /// Une chaine n'est pas un UUID v4 valide.
    #[error("la valeur {value:?} n'est pas un identifiant {kind} valide (UUID v4 attendu)")]
    InvalidIdentifier { kind: &'static str, value: String },

    /// La fin d'un creneau n'est pas strictement posterieure a son debut.
    #[error("la fin du creneau ({end}) doit etre strictement posterieure a son debut ({start})")]
    InvalidTimeSlot { start: Instant, end: Instant },

    /// On tente de reserver un creneau deja passe.
    #[error("impossible de reserver dans le passe : le creneau debute a {slot_start} alors qu'il est {now}")]
    BookingInThePast { slot_start: Instant, now: Instant },

    /// Le creneau depasse l'horizon de reservation autorise.
    #[error("impossible de reserver a plus de {max_days_ahead} jour(s) : le creneau debute a {slot_start}")]
    BookingTooFarInAdvance { slot_start: Instant, max_days_ahead: i32 },

    /// La duree du creneau est hors bornes.
    #[error("duree de reservation trop courte : {actual_minutes} min (minimum {limit_minutes} min)")]
    BookingTooShort { actual_minutes: i64, limit_minutes: i64 },

    /// La duree du creneau est hors bornes.
    #[error("duree de reservation trop longue : {actual_minutes} min (maximum {limit_minutes} min)")]
    BookingTooLong { actual_minutes: i64, limit_minutes: i64 },

    /// Le coeur de la machine a etats : toute transition non autorisee
    /// explicitement passe par ici.
    #[error("transition interdite : {from} -> {to}")]
    InvalidBookingTransition { from: BookingStatus, to: BookingStatus },

    /// Le creneau est deja passe ou termine.
    #[error("impossible d'annuler la reservation {booking_id} : son creneau est deja passe ou termine")]
    CannotCancelBooking { booking_id: BookingId },

    /// On tente de promouvoir une reservation qui n'etait pas en liste d'attente.
    #[error("la reservation {booking_id} n'est pas en liste d'attente : elle ne peut pas etre promue")]
    NotWaitlisted { booking_id: BookingId },

    /// La ressource n'a plus de capacite disponible sur le creneau demande.
    /// C'est le signal qui declenche la proposition de LISTE D'ATTENTE cote
    /// application.
    #[error("la ressource {resource_id} est complete sur le creneau {} -> {}", slot.start, slot.end)]
    ResourceFull { resource_id: ResourceId, slot: TimeSlot },

    /// Le nom d'une ressource ne peut pas etre vide.
    #[error("le nom de la ressource ne peut pas etre vide")]
    EmptyResourceName,

    /// La capacite d'une ressource doit etre >= 1.
    #[error("la capacite d'une ressource doit etre >= 1")]
    InvalidResourceCapacity,
}

/// Un port sortant qui a echoue, sans dire pourquoi.
///
/// C'est deliberement opaque : le domaine doit pouvoir dire « le depot n'a pas
/// repondu » sans nommer PostgreSQL, sqlx, ni `laravel::Error`. L'adapter
/// enferme son erreur technique ici, et l'adapter entrant la deballe pour la
/// journaliser.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct PortError {
    message: String,
    #[source]
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl PortError {
    /// Enferme une erreur technique (sqlx, IO, SMTP...) derriere le port.
    pub fn new<E>(error: E) -> Self
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let source = error.into();

        Self {
            message: source.to_string(),
            source: Some(source),
        }
    }

    /// Un echec de port sans erreur sous-jacente a transporter.
    pub fn message(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            source: None,
        }
    }
}

/// Ce que renvoie un port sortant.
pub type PortResult<T> = Result<T, PortError>;
