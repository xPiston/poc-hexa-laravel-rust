use laravel::db::AnyTransaction;

// Le schema du contexte Reservation, identique a celui des versions Go,
// Symfony et Quarkus du POC : meme noms de tables, meme types, memes valeurs
// de statut. Une base creee par l'une se lit par les autres.
//
// Les cles primaires sont des UUID en varchar(36) et non des entiers
// auto-incrementes, parce que c'est le DOMAINE qui genere les identifiants
// (`BookingId::generate()`) avant que la base ne voie la ligne. Un
// auto-increment forcerait l'agregat a exister sans identite le temps d'un
// aller-retour SQL.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resources", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.integer("capacity");
        })
        .await?;

    tx.schema()
        .create("bookings", |table| {
            table.string("id").length(36).primary();
            table.string("resource_id").length(36);
            table.string("attendee_id").length(36);
            table.timestamp("starts_at");
            table.timestamp("ends_at");
            table.string("status").length(40);
            table.boolean("waitlisted");
            table.timestamp("requested_at");

            // Les trois index servent les trois lectures du port
            // BookingRepository : chevauchement sur une ressource, candidates
            // a l'expiration, et « mes reservations ».
            table.index(["resource_id", "starts_at", "ends_at"]);
            table.index(["status", "requested_at"]);
            table.index("attendee_id");
        })
        .await
}
