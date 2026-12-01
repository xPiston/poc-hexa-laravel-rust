//! Les adapters ENTRANTS HTTP.
//!
//! Chaque handler lit la requete, construit une COMMANDE scalaire, appelle un
//! PORT ENTRANT (`Inject<dyn CreateBooking>` et non le handler concret) et
//! presente le resultat. Il ne contient aucune regle metier : c'est la meme
//! discipline que dans les versions Symfony, Quarkus et Go, et c'est ce qui
//! permet a la commande console `booking:create` d'appeler exactement le meme
//! use case sans une ligne partagee avec HTTP.
//!
//! Les LECTURES, elles, passent directement par le port `BookingRepository`
//! (CQRS-lite) : ecrire un use case pour « liste mes reservations » n'ajouterait
//! qu'une indirection.

pub mod bookings;
pub mod planning;
pub mod sessions;
