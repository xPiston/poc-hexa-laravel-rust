use crate::Instant;
use crate::errors::DomainError;

/// Un creneau horaire : un intervalle `[start, end[` immuable.
///
/// POURQUOI un type dedie et pas deux instants balades ?
///   - L'invariant « end > start » est garanti a la construction (`new`) : un
///     `TimeSlot` invalide ne peut jamais exister.
///   - La logique de chevauchement (`overlaps`) vit AVEC la donnee, pas
///     eparpillee dans des services. C'est « Tell, don't ask ».
///
/// Convention d'intervalle : demi-ouvert `[start, end[`. Deux creneaux qui se
/// touchent (10h-11h et 11h-12h) NE se chevauchent PAS.
///
/// Les champs sont publics (contrairement a `Booking` et `Resource`) car
/// `TimeSlot` est une pure valeur immuable sans invariant a proteger APRES
/// construction : il n'existe aucune methode qui pourrait le faire muter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSlot {
    pub start: Instant,
    pub end: Instant,
}

impl TimeSlot {
    /// Construit un creneau en validant `end > start`.
    pub fn new(start: Instant, end: Instant) -> Result<Self, DomainError> {
        if end <= start {
            return Err(DomainError::InvalidTimeSlot { start, end });
        }

        Ok(Self { start, end })
    }

    pub fn duration_minutes(&self) -> i64 {
        (self.end.as_second() - self.start.as_second()) / 60
    }

    /// Chevauchement demi-ouvert : `[10,11[` et `[11,12[` -> false ;
    /// `[10,11[` et `[10:30,11:30[` -> true.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    pub fn is_in_past(&self, now: Instant) -> bool {
        self.start < now
    }

    pub fn has_ended_by(&self, now: Instant) -> bool {
        self.end <= now
    }

    /// Le nombre de minutes entre « maintenant » et le debut du creneau
    /// (negatif si le creneau a deja commence).
    pub fn minutes_until_start(&self, now: Instant) -> i64 {
        (self.start.as_second() - now.as_second()) / 60
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: i64) -> Instant {
        Instant::from_second(hour * 3600).unwrap()
    }

    fn slot(from: i64, to: i64) -> TimeSlot {
        TimeSlot::new(at(from), at(to)).unwrap()
    }

    #[test]
    fn a_slot_that_ends_before_it_starts_cannot_exist() {
        assert!(TimeSlot::new(at(11), at(10)).is_err());
        assert!(TimeSlot::new(at(10), at(10)).is_err());
        assert!(TimeSlot::new(at(10), at(11)).is_ok());
    }

    #[test]
    fn touching_slots_do_not_overlap() {
        assert!(!slot(10, 11).overlaps(&slot(11, 12)));
        assert!(!slot(11, 12).overlaps(&slot(10, 11)));
    }

    #[test]
    fn partially_and_fully_covering_slots_overlap() {
        assert!(slot(10, 12).overlaps(&slot(11, 13)));
        assert!(slot(10, 14).overlaps(&slot(11, 12)));
        assert!(slot(11, 12).overlaps(&slot(10, 14)));
    }

    #[test]
    fn the_duration_is_counted_in_whole_minutes() {
        assert_eq!(slot(10, 12).duration_minutes(), 120);

        let quarter = TimeSlot::new(at(10), Instant::from_second(10 * 3600 + 900).unwrap()).unwrap();
        assert_eq!(quarter.duration_minutes(), 15);
    }

    #[test]
    fn minutes_until_start_goes_negative_once_the_slot_has_begun() {
        assert_eq!(slot(12, 13).minutes_until_start(at(10)), 120);
        assert_eq!(slot(12, 13).minutes_until_start(at(13)), -60);
    }

    #[test]
    fn a_slot_has_ended_once_now_reaches_its_end() {
        assert!(slot(10, 11).has_ended_by(at(11)));
        assert!(!slot(10, 11).has_ended_by(at(10)));
    }
}
