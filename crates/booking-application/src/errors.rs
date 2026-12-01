use booking_domain::{BookingId, DomainError, PortError, ResourceId};

/// Ce qui peut echouer dans un use case.
///
/// Trois familles, et l'adapter entrant les traduit chacune differemment :
///   - `Rule` : une regle metier a dit non. C'est un echec ATTENDU, et
///     l'utilisateur doit le lire (409 ou 422).
///   - `NotFound` : l'agregat n'existe pas. Ce n'est pas une violation de
///     regle metier, c'est un probleme d'orchestration -> 404. C'est pour ca
///     que ces variants vivent ici et non dans le domaine (meme decoupage que
///     `bookingapp.BookingNotFoundError` cote Go et
///     `Application\Booking\Exception` cote Symfony).
///   - `Port` : un adapter sortant a lache. C'est un echec INATTENDU -> 500,
///     journalise.
#[derive(Debug, thiserror::Error)]
pub enum UseCaseError {
    #[error(transparent)]
    Rule(#[from] DomainError),

    #[error("reservation introuvable : {0}")]
    BookingNotFound(BookingId),

    #[error("ressource introuvable : {0}")]
    ResourceNotFound(ResourceId),

    /// Une date recue d'un adapter n'est pas lisible. Le domaine ne parle
    /// qu'en instants ; c'est ici, a la frontiere, qu'on traduit une chaine.
    #[error("la valeur {0:?} n'est pas une date lisible")]
    UnreadableInstant(String),

    #[error(transparent)]
    Port(#[from] PortError),
}

pub type UseCaseResult<T> = Result<T, UseCaseError>;
