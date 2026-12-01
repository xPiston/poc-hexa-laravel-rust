use booking_application::UseCaseError;
use booking_domain::DomainError;
use laravel::http::StatusCode;

/// Traduit une erreur de l'hexagone en erreur HTTP, en UN SEUL endroit.
///
/// C'est l'equivalent du `writeError` de la version Go et du
/// `DomainExceptionListener` de la version Symfony : le DOMAINE ne connait pas
/// les codes HTTP, et l'adapter entrant est seul a decider que « ressource
/// complete » vaut 409 et « creneau dans le passe » vaut 422.
///
/// Et contrairement aux deux autres, celui-ci est EXHAUSTIF par construction :
/// `DomainError` est une enumeration, donc ajouter une regle metier sans lui
/// donner de code HTTP ne compile pas. Pas de branche par defaut qui avale
/// silencieusement une nouvelle regle en 500.
pub fn into_http(error: UseCaseError) -> laravel::Error {
    let status = status_of(&error);

    laravel::Error::new(status, error)
}

fn status_of(error: &UseCaseError) -> StatusCode {
    match error {
        // Un conflit d'etat : la demande etait legitime, le monde a change.
        UseCaseError::Rule(
            DomainError::ResourceFull { .. }
            | DomainError::InvalidBookingTransition { .. }
            | DomainError::CannotCancelBooking { .. }
            | DomainError::NotWaitlisted { .. },
        ) => StatusCode::CONFLICT,

        // Une donnee refusee par une regle de validite.
        UseCaseError::Rule(
            DomainError::InvalidIdentifier { .. }
            | DomainError::InvalidTimeSlot { .. }
            | DomainError::BookingInThePast { .. }
            | DomainError::BookingTooFarInAdvance { .. }
            | DomainError::BookingTooShort { .. }
            | DomainError::BookingTooLong { .. }
            | DomainError::EmptyResourceName
            | DomainError::InvalidResourceCapacity,
        )
        | UseCaseError::UnreadableInstant(_) => StatusCode::UNPROCESSABLE_ENTITY,

        UseCaseError::BookingNotFound(_) | UseCaseError::ResourceNotFound(_) => StatusCode::NOT_FOUND,

        // Un port sortant a lache : c'est une panne, pas une reponse. 5xx, et
        // Laravel la journalise et cache son message aux utilisateurs.
        UseCaseError::Port(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Vrai quand l'echec est une REPONSE du metier (4xx) et non une panne (5xx).
/// L'interface affiche les premieres, et laisse Laravel journaliser les
/// secondes.
pub fn is_expected(error: &UseCaseError) -> bool {
    !status_of(error).is_server_error()
}

/// La phrase que l'utilisateur lit.
///
/// Les messages de `DomainError` sont ecrits pour les journaux et les
/// developpeurs : « transition interdite : CONFIRMEE -> CONFIRMEE » est exact
/// et illisible. Le domaine ne doit pas porter les textes de l'interface — il
/// ne sait meme pas qu'il y en a une — donc c'est l'adapter entrant qui les
/// ecrit, ici. La version React du POC faisait la meme chose, mais dans le
/// navigateur, ou le texte etait decide en lisant un code HTTP : on avait donc
/// un `switch` sur des 409/422 en TypeScript pour deviner laquelle des neuf
/// regles avait parle. Ici le `match` porte sur la regle elle-meme.
pub fn message_for_user(error: &UseCaseError) -> String {
    let message = match error {
        UseCaseError::Rule(DomainError::ResourceFull { .. }) => "Ce créneau n'est plus disponible.",
        UseCaseError::Rule(DomainError::InvalidBookingTransition { .. }) => {
            "Cette réservation n'est plus dans un état qui permet cette action."
        }
        UseCaseError::Rule(DomainError::CannotCancelBooking { .. }) => {
            "Ce créneau est déjà passé ou terminé : il ne peut plus être annulé."
        }
        UseCaseError::Rule(DomainError::NotWaitlisted { .. }) => "Cette réservation n'est pas en liste d'attente.",
        UseCaseError::Rule(DomainError::BookingInThePast { .. }) => "Impossible de réserver dans le passé.",
        UseCaseError::Rule(DomainError::BookingTooFarInAdvance { max_days_ahead, .. }) => {
            return format!("Impossible de réserver à plus de {max_days_ahead} jours.");
        }
        UseCaseError::Rule(DomainError::BookingTooShort { limit_minutes, .. }) => {
            return format!("Un créneau doit durer au moins {limit_minutes} minutes.");
        }
        UseCaseError::Rule(DomainError::BookingTooLong { limit_minutes, .. }) => {
            return format!("Un créneau ne peut pas durer plus de {} heures.", limit_minutes / 60);
        }
        UseCaseError::Rule(DomainError::InvalidTimeSlot { .. }) => {
            "La fin du créneau doit être postérieure à son début."
        }
        UseCaseError::BookingNotFound(_) => "Cette réservation n'existe plus.",
        UseCaseError::ResourceNotFound(_) => "Cette ressource n'existe plus.",

        // Ces trois-la ne devraient pas arriver depuis l'interface : le
        // formulaire valide deja les formats. On reste poli sans rien
        // promettre, et le message technique part dans les journaux.
        UseCaseError::Rule(
            DomainError::InvalidIdentifier { .. }
            | DomainError::EmptyResourceName
            | DomainError::InvalidResourceCapacity,
        )
        | UseCaseError::UnreadableInstant(_) => "Les données envoyées sont invalides.",

        UseCaseError::Port(_) => "Une erreur inattendue est survenue.",
    };

    message.to_owned()
}

/// Vrai quand la ressource est complete sur le creneau demande. C'est le seul
/// echec metier que l'interface transforme en PROPOSITION (« rejoindre la
/// liste d'attente ? ») au lieu d'un message d'erreur.
pub fn is_resource_full(error: &UseCaseError) -> bool {
    matches!(error, UseCaseError::Rule(DomainError::ResourceFull { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use booking_domain::{BookingId, BookingStatus};

    #[test]
    fn a_state_conflict_is_a_conflict() {
        let error = UseCaseError::Rule(DomainError::InvalidBookingTransition {
            from: BookingStatus::Confirmed,
            to: BookingStatus::Confirmed,
        });

        assert_eq!(status_of(&error), StatusCode::CONFLICT);
    }

    #[test]
    fn a_missing_aggregate_is_not_found() {
        let error = UseCaseError::BookingNotFound(BookingId::generate());

        assert_eq!(status_of(&error), StatusCode::NOT_FOUND);
    }

    #[test]
    fn a_broken_rule_about_the_slot_is_unprocessable() {
        let error = UseCaseError::UnreadableInstant("demain".to_owned());

        assert_eq!(status_of(&error), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
