use laravel::inertia;
use serde::Serialize;
use serde_json::json;

/// Les messages que le layout affiche en toasts.
///
/// Ils passent par `inertia::flash` et non par les props : un message flash
/// est livre dans le champ `flash` de la page, donc le bouton « retour » du
/// navigateur ne le fait pas reapparaitre. Un « Réservation annulée. » qui
/// revient quand on revient en arriere est exactement le genre de detail qui
/// fait douter de ce qu'on vient de faire.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Success,
    Error,
    Warning,
    Info,
}

pub fn flash(level: Level, message: impl Into<String>) -> laravel::Result<()> {
    flash_all(&[(level, message.into())])
}

/// Une annulation peut avoir deux choses a dire d'un coup : la penalite
/// appliquee, et la personne promue depuis la liste d'attente.
pub fn flash_all(toasts: &[(Level, String)]) -> laravel::Result<()> {
    let payload: Vec<_> = toasts
        .iter()
        .map(|(level, message)| json!({ "level": level, "message": message }))
        .collect();

    inertia::flash("toasts", payload)
}
