use laravel::model::model;
use laravel::time::Timestamp;

/// Une LIGNE de la table `bookings`.
///
/// Aucune regle metier ici : pas de machine a etats, pas d'invariant. `status`
/// est une `String` et pas un `BookingStatus`, parce que c'est ce que la
/// colonne contient ; c'est le mapper (`super::super::infrastructure`) qui
/// decide si cette chaine est un statut valide, et qui echoue bruyamment
/// sinon.
///
/// Le nom de table doit etre declare : la convention de Laravel pluralise le
/// nom du struct, et `BookingRecord` donnerait `booking_records`.
#[model(table = "bookings")]
pub struct BookingRecord {
    pub id: String,
    pub resource_id: String,
    pub attendee_id: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub status: String,
    pub waitlisted: bool,
    pub requested_at: Timestamp,
}
