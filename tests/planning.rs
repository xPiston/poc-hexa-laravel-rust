mod support;

use laravel::testing::prelude::*;

/// La grille est calculee par le serveur, donc elle est testable sans
/// navigateur : on verifie que l'heure occupee est bien celle de la
/// reservation confirmee, et aucune autre.
#[laravel::test]
async fn the_grid_marks_the_hours_a_confirmed_booking_covers(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    // Demain, de 9 h a 11 h : deux cases prises.
    let start = support::in_hours(24)
        .strftime("%Y-%m-%dT09:00:00Z")
        .to_string()
        .parse()?;
    let end = support::in_hours(24)
        .strftime("%Y-%m-%dT11:00:00Z")
        .to_string()
        .parse()?;
    support::confirmed(&room, &user, start, end).await?;

    let page = app
        .get(format!("/?resource={room}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Planning")
        .equals("resource_id", room.to_string())
        .equals("week", 0)
        .has_count("days", 7)
        .has_count("hours", 11)
        .satisfies("days", |days: Vec<serde_json::Value>| {
            days.iter()
                .filter_map(|day| day["taken_hours"].as_array())
                .any(|hours| hours == &vec![json!(9), json!(10)])
        })
        .etc();

    Ok(())
}

/// Un « hold » EN_ATTENTE ne consomme pas la capacite, donc il ne doit pas
/// noircir la grille : sinon deux personnes ne pourraient plus se disputer un
/// creneau, et tout le modele optimiste tomberait.
#[laravel::test]
async fn a_pending_booking_does_not_fill_the_grid(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    support::pending(&room, &user, support::in_hours(25), support::in_hours(26)).await?;

    app.get(format!("/?resource={room}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("days", |days: Vec<serde_json::Value>| {
            days.iter()
                .all(|day| day["taken_hours"].as_array().is_some_and(Vec::is_empty))
        })
        .etc();

    Ok(())
}

/// Une URL mise en favori avec une ressource disparue ou une semaine
/// absurde ne doit pas donner une erreur : il n'y a pas de formulaire
/// precedent sur lequel l'afficher.
#[laravel::test]
async fn a_bookmarked_url_with_junk_filters_still_renders(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    app.get("/?resource=salle-everest&week=abc")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Planning")
        .equals("resource_id", room.to_string())
        .equals("week", 0)
        .etc();

    Ok(())
}

#[laravel::test]
async fn the_week_can_be_moved(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    support::room("Salle Everest", 1).await?;

    let next = app.get("/?week=1").acting_as(&user).await.assert_ok().assert_inertia();

    next.equals("week", 1).etc();

    Ok(())
}

/// Avant le premier `db:seed`, la page doit s'afficher vide plutot que casser.
#[laravel::test]
async fn an_empty_catalogue_renders_an_empty_planning(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Planning")
        .has_count("resources", 0)
        .has_count("days", 0)
        .etc();

    Ok(())
}
