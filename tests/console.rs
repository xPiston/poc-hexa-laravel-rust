mod support;

use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// La preuve qui compte dans ce POC : la commande console appelle le MEME use
/// case que le handler HTTP, et personne n'a eu besoin de partager du code
/// entre les deux adapters.
#[laravel::test]
async fn the_console_books_through_the_same_use_case(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    app.command(&format!(
        "booking:create {room} {} {} {}",
        user.attendee_id,
        support::form_instant(support::in_hours(24)),
        support::form_instant(support::in_hours(25)),
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("EN_ATTENTE");

    app.assert_database_has(
        "bookings",
        json!({ "attendee_id": user.attendee_id, "status": "EN_ATTENTE", "waitlisted": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_console_can_join_the_waitlist(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let start = support::in_hours(24);
    let end = support::in_hours(25);
    support::confirmed(&room, &alice, start, end).await?;

    app.command(&format!(
        "booking:create {room} {} {} {} --join-waitlist",
        bob.attendee_id,
        support::form_instant(start),
        support::form_instant(end),
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("liste d'attente");

    app.assert_database_has(
        "bookings",
        json!({ "attendee_id": bob.attendee_id, "waitlisted": true }),
    )
    .await;

    Ok(())
}

/// Sans `--join-waitlist`, une ressource complete fait echouer la commande :
/// la meme regle du domaine qu'en HTTP, avec un code de sortie non nul.
#[laravel::test]
async fn a_full_resource_fails_the_command(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let start = support::in_hours(24);
    let end = support::in_hours(25);
    support::confirmed(&room, &alice, start, end).await?;

    app.command(&format!(
        "booking:create {room} {} {} {}",
        bob.attendee_id,
        support::form_instant(start),
        support::form_instant(end),
    ))
    .await
    .assert_failed();

    app.assert_database_count("bookings", 1).await;

    Ok(())
}

/// Le use case que l'interface n'expose pas du tout : il n'existe que pour
/// cette commande, planifiee toutes les cinq minutes.
#[laravel::test]
async fn stale_holds_are_expired_and_fresh_ones_are_left_alone(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let stale = support::pending(&room, &user, support::in_hours(48), support::in_hours(49)).await?;

    // Un quart d'heure plus tard, le hold est perime. Celui qu'on pose
    // maintenant, non.
    app.travel(16.minutes());

    let fresh = support::pending(&room, &user, support::in_hours(72), support::in_hours(73)).await?;

    app.command("booking:expire-pending")
        .await
        .assert_successful()
        .assert_error_output_contains("1 reservation(s) expiree(s)");

    app.assert_database_has("bookings", json!({ "id": stale.to_string(), "status": "EXPIREE" }))
        .await;
    app.assert_database_has("bookings", json!({ "id": fresh.to_string(), "status": "EN_ATTENTE" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn expiring_nothing_is_not_a_failure(app: Application) {
    app.command("booking:expire-pending")
        .await
        .assert_successful()
        .assert_error_output_contains("Aucune reservation a expirer");
}
