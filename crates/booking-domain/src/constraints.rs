use crate::Instant;
use crate::errors::DomainError;
use crate::time_slot::TimeSlot;

/// Les regles de VALIDITE d'un creneau a la reservation, regroupees en un seul
/// type parametrable (au lieu de constantes disseminees) :
///
///   - duree minimale / maximale ;
///   - horizon maximal de reservation (X jours a l'avance) ;
///   - delai d'expiration d'une reservation restee EN_ATTENTE.
///
/// `assert_bookable` applique le principe fail-fast : la premiere regle violee
/// renvoie son erreur metier dediee. On ne renvoie pas une liste d'erreurs
/// ici, car c'est un invariant de domaine et pas une validation de formulaire
/// (ca, c'est le role de l'adapter HTTP et de `#[laravel::input]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookingConstraints {
    pub min_duration_minutes: i64,
    pub max_duration_minutes: i64,
    pub max_days_ahead: i32,
    pub pending_expiration_minutes: i64,
}

impl Default for BookingConstraints {
    /// Les valeurs par defaut du POC : 15 min a 8 h, 30 jours a l'avance,
    /// expiration des reservations non confirmees au bout de 15 min.
    fn default() -> Self {
        Self {
            min_duration_minutes: 15,
            max_duration_minutes: 8 * 60,
            max_days_ahead: 30,
            pending_expiration_minutes: 15,
        }
    }
}

impl BookingConstraints {
    pub fn assert_bookable(&self, slot: &TimeSlot, now: Instant) -> Result<(), DomainError> {
        if slot.is_in_past(now) {
            return Err(DomainError::BookingInThePast {
                slot_start: slot.start,
                now,
            });
        }

        let latest_start = now.as_second() + i64::from(self.max_days_ahead) * 86_400;
        if slot.start.as_second() > latest_start {
            return Err(DomainError::BookingTooFarInAdvance {
                slot_start: slot.start,
                max_days_ahead: self.max_days_ahead,
            });
        }

        let duration = slot.duration_minutes();
        if duration < self.min_duration_minutes {
            return Err(DomainError::BookingTooShort {
                actual_minutes: duration,
                limit_minutes: self.min_duration_minutes,
            });
        }
        if duration > self.max_duration_minutes {
            return Err(DomainError::BookingTooLong {
                actual_minutes: duration,
                limit_minutes: self.max_duration_minutes,
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Instant {
        Instant::from_second(minutes * 60).unwrap()
    }

    const NOW: i64 = 1_000_000;

    fn now() -> Instant {
        at(NOW)
    }

    fn slot(from: i64, to: i64) -> TimeSlot {
        TimeSlot::new(at(from), at(to)).unwrap()
    }

    #[test]
    fn a_slot_in_the_future_of_the_right_length_is_bookable() {
        let constraints = BookingConstraints::default();

        assert_eq!(constraints.assert_bookable(&slot(NOW + 60, NOW + 120), now()), Ok(()));
    }

    #[test]
    fn a_slot_in_the_past_is_refused() {
        let constraints = BookingConstraints::default();

        assert!(matches!(
            constraints.assert_bookable(&slot(NOW - 60, NOW + 60), now()),
            Err(DomainError::BookingInThePast { .. })
        ));
    }

    #[test]
    fn a_slot_beyond_the_horizon_is_refused() {
        let constraints = BookingConstraints::default();
        let beyond = NOW + 31 * 24 * 60;

        assert!(matches!(
            constraints.assert_bookable(&slot(beyond, beyond + 60), now()),
            Err(DomainError::BookingTooFarInAdvance { max_days_ahead: 30, .. })
        ));
    }

    #[test]
    fn the_horizon_itself_is_still_bookable() {
        let constraints = BookingConstraints::default();
        let edge = NOW + 30 * 24 * 60;

        assert_eq!(constraints.assert_bookable(&slot(edge, edge + 60), now()), Ok(()));
    }

    #[test]
    fn a_slot_too_short_or_too_long_is_refused() {
        let constraints = BookingConstraints::default();

        assert!(matches!(
            constraints.assert_bookable(&slot(NOW + 60, NOW + 70), now()),
            Err(DomainError::BookingTooShort {
                actual_minutes: 10,
                limit_minutes: 15
            })
        ));
        assert!(matches!(
            constraints.assert_bookable(&slot(NOW + 60, NOW + 60 + 9 * 60), now()),
            Err(DomainError::BookingTooLong {
                actual_minutes: 540,
                limit_minutes: 480
            })
        ));
    }

    #[test]
    fn the_rules_are_checked_in_order_so_the_first_failure_is_reported() {
        let constraints = BookingConstraints::default();

        // Un creneau passe ET trop court : c'est le passe qui est signale.
        assert!(matches!(
            constraints.assert_bookable(&slot(NOW - 20, NOW - 10), now()),
            Err(DomainError::BookingInThePast { .. })
        ));
    }
}
