use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::User;

pub struct HandleInertiaRequests;

/// Ce que chaque page sait de l'utilisateur connecte.
///
/// Un `User` complet serait plus court a ecrire, mais il porte `attendee_id`,
/// qui est l'identite du participant dans le domaine. Chaque prop part dans le
/// navigateur : on n'envoie que ce que l'en-tete affiche.
#[derive(Serialize)]
struct Viewer {
    name: String,
    email: String,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let viewer = request.user::<User>().await?.map(|user| Viewer {
            name: user.name.clone(),
            email: user.email.clone(),
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": viewer }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    /// L'historique du navigateur garde les props de chaque page. Sans
    /// chiffrement, le bouton « retour » reaffiche le planning et les
    /// reservations d'une session fermee.
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
