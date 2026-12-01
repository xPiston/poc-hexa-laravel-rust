use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{bookings, planning, sessions};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/", planning::show);

        // Les reservations et leurs deux sous-ressources. Avec Inertia il n'y
        // a plus d'API REST a exposer : une page rend son propre etat et un
        // formulaire poste vers le meme serveur. Les quatre routes
        // d'ecriture correspondent une pour une aux quatre use cases de
        // `booking-application`.
        route.get("/mes-reservations", bookings::index);
        route.post("/bookings", bookings::store);
        route.post("/bookings/{booking}/confirmations", bookings::confirmations::store);
        route.post("/bookings/{booking}/cancellations", bookings::cancellations::store);
    });

    route.fallback(async || laravel::abort(404));
}
