use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;

use crate::http::handlers::planning;
use crate::models::User;

/// La session de connexion, traitee comme une ressource : `create` affiche le
/// formulaire, `store` ouvre la session, `destroy` la ferme. Les trois actions
/// CRUD standards, plutot que `show_login` / `login` / `logout`.
#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

/// `#[laravel::auth::page(login)]` dit au framework ou envoyer un visiteur non
/// connecte : c'est ce qui fait fonctionner la middleware `Authenticate` et
/// `Redirect::intended` sans qu'on code la moindre redirection.
#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", ())
}

pub async fn store(auth: Auth<User>, Valid(credentials): Valid<Credentials>) -> laravel::Result<Redirect> {
    auth.attempt(&credentials.email, &credentials.password)
        .remember(credentials.remember)
        .await?;

    Ok(Redirect::intended(planning::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    // L'historique du navigateur garde les props de chaque page visitee. Sans
    // ca, le bouton « retour » reaffiche le planning d'un utilisateur
    // deconnecte.
    inertia.clear_history();

    Ok(redirect!(create))
}
