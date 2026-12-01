/// La machine a etats de la reservation.
///
/// ```text
/// EN_ATTENTE --> CONFIRMEE --> TERMINEE
/// EN_ATTENTE --> CONFIRMEE --> ANNULEE | ANNULEE_AVEC_PENALITE
/// EN_ATTENTE --> EXPIREE   (si non confirmee a temps)
/// ```
///
/// Les transitions AUTORISEES sont declarees une seule fois, ici. Tout le
/// reste est interdit et renvoie `DomainError::InvalidBookingTransition`
/// (voir `Booking::transition_to`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookingStatus {
    Pending,
    Confirmed,
    Completed,
    Cancelled,
    CancelledWithPenalty,
    Expired,
}

impl BookingStatus {
    /// La representation stockee en base et envoyee au front. Elle est en
    /// francais et identique dans les quatre versions du POC, pour qu'une
    /// meme base de donnees puisse etre lue par n'importe laquelle.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "EN_ATTENTE",
            Self::Confirmed => "CONFIRMEE",
            Self::Completed => "TERMINEE",
            Self::Cancelled => "ANNULEE",
            Self::CancelledWithPenalty => "ANNULEE_AVEC_PENALITE",
            Self::Expired => "EXPIREE",
        }
    }

    /// L'inverse de `as_str`, pour rehydrater depuis le stockage.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "EN_ATTENTE" => Some(Self::Pending),
            "CONFIRMEE" => Some(Self::Confirmed),
            "TERMINEE" => Some(Self::Completed),
            "ANNULEE" => Some(Self::Cancelled),
            "ANNULEE_AVEC_PENALITE" => Some(Self::CancelledWithPenalty),
            "EXPIREE" => Some(Self::Expired),
            _ => None,
        }
    }

    /// Les etats atteignables depuis l'etat courant.
    pub const fn allowed_transitions(self) -> &'static [Self] {
        match self {
            Self::Pending => &[Self::Confirmed, Self::Expired],
            Self::Confirmed => &[Self::Completed, Self::Cancelled, Self::CancelledWithPenalty],
            _ => &[],
        }
    }

    pub fn can_transition_to(self, target: Self) -> bool {
        self.allowed_transitions().contains(&target)
    }

    /// Un etat terminal : plus aucune transition possible.
    pub fn is_final(self) -> bool {
        self.allowed_transitions().is_empty()
    }

    pub fn is_cancelled(self) -> bool {
        matches!(self, Self::Cancelled | Self::CancelledWithPenalty)
    }
}

impl std::fmt::Display for BookingStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::BookingStatus;
    use super::BookingStatus::*;

    #[test]
    fn a_pending_booking_can_only_be_confirmed_or_expire() {
        assert!(Pending.can_transition_to(Confirmed));
        assert!(Pending.can_transition_to(Expired));

        assert!(!Pending.can_transition_to(Completed));
        assert!(!Pending.can_transition_to(Cancelled));
        assert!(!Pending.can_transition_to(Pending));
    }

    #[test]
    fn a_confirmed_booking_can_be_completed_or_cancelled() {
        assert!(Confirmed.can_transition_to(Completed));
        assert!(Confirmed.can_transition_to(Cancelled));
        assert!(Confirmed.can_transition_to(CancelledWithPenalty));

        assert!(!Confirmed.can_transition_to(Expired));
        assert!(!Confirmed.can_transition_to(Pending));
    }

    #[test]
    fn the_terminal_states_are_terminal() {
        for status in [Completed, Cancelled, CancelledWithPenalty, Expired] {
            assert!(status.is_final(), "{status} devrait etre terminal");
        }

        assert!(!Pending.is_final());
        assert!(!Confirmed.is_final());
    }

    #[test]
    fn every_status_round_trips_through_its_stored_form() {
        for status in [Pending, Confirmed, Completed, Cancelled, CancelledWithPenalty, Expired] {
            assert_eq!(BookingStatus::parse(status.as_str()), Some(status));
        }

        assert_eq!(BookingStatus::parse("PENDING"), None);
    }
}
