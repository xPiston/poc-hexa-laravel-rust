mod support;

use laravel::testing::prelude::*;

#[laravel::test]
async fn a_guest_is_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/mes-reservations").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn an_attendee_can_log_in(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.post("/login")
        .form([("email", "alice@booking.test"), ("password", "password")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&user);

    Ok(())
}

/// L'adresse est normalisee avant la recherche : sur PostgreSQL la comparaison
/// de texte est sensible a la casse, donc sans `#[transform(lowercase)]` une
/// majuscule suffirait a faire echouer la connexion.
#[laravel::test]
async fn the_email_case_does_not_matter(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.post("/login")
        .form([("email", "Alice@Booking.TEST"), ("password", "password")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_refused(app: Application) -> laravel::Result<()> {
    support::attendee("Alice Martin", "alice@booking.test").await?;

    app.post("/login")
        .from("/login")
        .form([("email", "alice@booking.test"), ("password", "nope")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_logged_in_attendee_is_sent_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.get("/login").acting_as(&user).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = support::attendee("Alice Martin", "alice@booking.test").await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
