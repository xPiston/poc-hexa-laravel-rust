use crate::Instant;
use crate::time_slot::TimeSlot;

/// Au-dela du seuil, annulation libre ; en-deca, annulation AVEC PENALITE.
///
/// On encapsule la regle « 24 h » dans un type configurable plutot que de la
/// coder en dur, pour deux raisons :
///   - reutilisabilite : un cabinet medical voudra 48 h, un pret de materiel 2 h ;
///   - testabilite : on injecte une politique deterministe dans les tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancellationPolicy {
    pub penalty_threshold_minutes: i64,
}

impl Default for CancellationPolicy {
    /// Penalite si l'annulation arrive a moins de 24 h du creneau.
    fn default() -> Self {
        Self::within_hours(24)
    }
}

impl CancellationPolicy {
    pub const fn within_hours(hours: i64) -> Self {
        Self {
            penalty_threshold_minutes: hours * 60,
        }
    }

    /// Une penalite s'applique si le creneau debute dans MOINS que le seuil.
    pub fn applies_penalty(&self, slot: &TimeSlot, now: Instant) -> bool {
        slot.minutes_until_start(now) < self.penalty_threshold_minutes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: i64) -> Instant {
        Instant::from_second(hour * 3600).unwrap()
    }

    #[test]
    fn the_penalty_applies_strictly_inside_the_threshold() {
        let policy = CancellationPolicy::default();
        let slot = TimeSlot::new(at(100), at(101)).unwrap();

        assert!(!policy.applies_penalty(&slot, at(75))); // 25 h avant
        assert!(!policy.applies_penalty(&slot, at(76))); // pile 24 h avant
        assert!(policy.applies_penalty(&slot, at(77))); // 23 h avant
    }

    #[test]
    fn a_slot_that_has_already_started_is_always_penalised() {
        let policy = CancellationPolicy::default();
        let slot = TimeSlot::new(at(100), at(101)).unwrap();

        assert!(policy.applies_penalty(&slot, at(100)));
    }

    #[test]
    fn the_threshold_is_configurable() {
        let policy = CancellationPolicy::within_hours(48);
        let slot = TimeSlot::new(at(100), at(101)).unwrap();

        assert!(policy.applies_penalty(&slot, at(60))); // 40 h avant
        assert!(!policy.applies_penalty(&slot, at(50))); // 50 h avant
    }
}
