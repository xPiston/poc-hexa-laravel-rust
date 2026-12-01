mod support;

use laravel::testing::prelude::*;

/// Chacun ne voit que ses creneaux. Le domaine ne connait pas les comptes : il
/// filtre sur `attendee_id`, et c'est l'adapter qui sait que l'utilisateur
/// connecte en porte un.
#[laravel::test]
async fn an_attendee_only_sees_their_own_bookings(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 2).await?;

    support::confirmed(&room, &alice, support::in_hours(24), support::in_hours(25)).await?;
    support::confirmed(&room, &bob, support::in_hours(48), support::in_hours(49)).await?;

    app.get("/mes-reservations")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bookings")
        .has_count("bookings", 1)
        .first("bookings", |booking| {
            booking.equals("attendee_id", alice.attendee_id.clone()).etc()
        })
        .etc();

    Ok(())
}

#[laravel::test]
async fn booking_a_free_slot_creates_a_hold(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    app.post("/bookings")
        .acting_as(&user)
        .form([
            ("resource_id", room.to_string()),
            ("starts_at", support::form_instant(support::in_hours(24))),
            ("ends_at", support::form_instant(support::in_hours(25))),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "bookings",
        json!({
            "resource_id": room.to_string(),
            "attendee_id": user.attendee_id,
            "status": "EN_ATTENTE",
            "waitlisted": false,
        }),
    )
    .await;

    Ok(())
}

/// La ressource est complete : l'interface ne montre pas une erreur, elle
/// propose la liste d'attente. Le creneau demande revient dans le flash pour
/// que la boite de dialogue puisse se rouvrir dessus.
#[laravel::test]
async fn a_full_slot_offers_the_waitlist_instead_of_failing(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let start = support::in_hours(24);
    let end = support::in_hours(25);
    support::confirmed(&room, &alice, start, end).await?;

    app.post("/bookings")
        .acting_as(&bob)
        .from("/")
        .form([
            ("resource_id", room.to_string()),
            ("starts_at", support::form_instant(start)),
            ("ends_at", support::form_instant(end)),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .has_flash("waitlist_offer")
        .flash("waitlist_offer.resource_id", room.to_string())
        .etc();

    app.assert_database_count("bookings", 1).await;

    Ok(())
}

#[laravel::test]
async fn joining_the_waitlist_creates_a_waitlisted_booking(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let start = support::in_hours(24);
    let end = support::in_hours(25);
    support::confirmed(&room, &alice, start, end).await?;

    app.post("/bookings")
        .acting_as(&bob)
        .form([
            ("resource_id", room.to_string()),
            ("starts_at", support::form_instant(start)),
            ("ends_at", support::form_instant(end)),
            ("join_waitlist", "1".to_owned()),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "bookings",
        json!({ "attendee_id": bob.attendee_id, "status": "EN_ATTENTE", "waitlisted": true }),
    )
    .await;

    Ok(())
}

/// La validation du formulaire est TECHNIQUE : un identifiant qui n'est pas un
/// UUID et une date mal formee reviennent comme des erreurs de champ, avant
/// que le domaine ne soit appele.
#[laravel::test]
async fn a_malformed_form_comes_back_as_field_errors(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    support::room("Salle Everest", 1).await?;

    app.post("/bookings")
        .acting_as(&user)
        .from("/")
        .form([
            ("resource_id", "salle-everest".to_owned()),
            ("starts_at", "demain matin".to_owned()),
            ("ends_at", support::form_instant(support::in_hours(25))),
        ])
        .await
        .assert_redirect_back_with_errors(&["resource_id", "starts_at"]);

    app.assert_database_empty("bookings").await;

    Ok(())
}

/// La regle metier, elle, n'est pas dans le formulaire : elle vient du
/// domaine, et l'adapter la transforme en message lisible.
#[laravel::test]
async fn a_slot_in_the_past_is_refused_by_the_domain(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    app.post("/bookings")
        .acting_as(&user)
        .from("/")
        .form([
            ("resource_id", room.to_string()),
            ("starts_at", support::form_instant(support::in_hours(-48))),
            ("ends_at", support::form_instant(support::in_hours(-47))),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toasts.0.message", "Impossible de réserver dans le passé.")
        .etc();

    app.assert_database_empty("bookings").await;

    Ok(())
}

#[laravel::test]
async fn confirming_a_hold_consumes_the_capacity(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let booking = support::pending(&room, &user, support::in_hours(24), support::in_hours(25)).await?;

    app.post(format!("/bookings/{booking}/confirmations"))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_has("bookings", json!({ "id": booking.to_string(), "status": "CONFIRMEE" }))
        .await;

    Ok(())
}

/// Les versions Go, Symfony et Quarkus du POC laissent n'importe quel compte
/// connecte confirmer la reservation d'un autre. 404, et pas 403 : un
/// identifiant qui n'est pas le votre ne doit meme pas confirmer qu'il existe.
#[laravel::test]
async fn somebody_elses_booking_does_not_exist(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let hold = support::pending(&room, &alice, support::in_hours(24), support::in_hours(25)).await?;
    let confirmed = support::confirmed(&room, &alice, support::in_hours(48), support::in_hours(49)).await?;

    app.post(format!("/bookings/{hold}/confirmations"))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.post(format!("/bookings/{confirmed}/cancellations"))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.assert_database_has("bookings", json!({ "id": hold.to_string(), "status": "EN_ATTENTE" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_booking_that_does_not_exist_is_a_404(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.post("/bookings/6f1c3f2e-0000-4000-8000-000000000000/confirmations")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

/// Le scenario complet, par HTTP : Alice annule a moins de 24 h, donc avec
/// penalite, et Bob est promu depuis la liste d'attente dans la meme requete.
#[laravel::test]
async fn cancelling_applies_the_penalty_and_promotes_the_waitlist(app: Application) -> laravel::Result<()> {
    let alice = support::attendee("Alice Martin", "alice@booking.test").await?;
    let bob = support::attendee("Bob Durand", "bob@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let start = support::in_hours(6);
    let end = support::in_hours(7);
    let alices = support::confirmed(&room, &alice, start, end).await?;
    let bobs = support::waiting(&room, &bob, start, end).await?;

    let mail = laravel::mail::fake();

    app.post(format!("/bookings/{alices}/cancellations"))
        .acting_as(&alice)
        .from("/mes-reservations")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .has_flash("toasts")
        .flash("toasts.1.level", "info")
        .etc();

    app.assert_database_has(
        "bookings",
        json!({ "id": alices.to_string(), "status": "ANNULEE_AVEC_PENALITE" }),
    )
    .await;
    app.assert_database_has(
        "bookings",
        json!({ "id": bobs.to_string(), "status": "CONFIRMEE", "waitlisted": true }),
    )
    .await;

    // Le notificateur a retrouve le compte derriere l'AttendeeId du domaine :
    // c'est bien Bob qui est prevenu, et personne d'autre.
    mail.assert_sent_times::<laravel::mail::Message>(1)
        .assert_sent_where::<laravel::mail::Message>(|email| email.has_to(&bob.email));

    Ok(())
}

#[laravel::test]
async fn cancelling_well_ahead_costs_nothing_and_promotes_nobody(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;
    let room = support::room("Salle Everest", 1).await?;

    let booking = support::confirmed(&room, &user, support::in_hours(72), support::in_hours(73)).await?;

    let mail = laravel::mail::fake();

    app.post(format!("/bookings/{booking}/cancellations"))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_has("bookings", json!({ "id": booking.to_string(), "status": "ANNULEE" }))
        .await;

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_book_anything(app: Application) -> laravel::Result<()> {
    let room = support::room("Salle Everest", 1).await?;

    app.post("/bookings")
        .form([
            ("resource_id", room.to_string()),
            ("starts_at", support::form_instant(support::in_hours(24))),
            ("ends_at", support::form_instant(support::in_hours(25))),
        ])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("bookings").await;

    Ok(())
}
