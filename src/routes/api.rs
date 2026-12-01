use laravel::prelude::*;
use serde_json::json;

/// Le POC n'expose plus d'API REST : avec Inertia, le front est servi par les
/// memes routes `web` que les pages, et il n'y a pas de second client a
/// nourrir. Les trois autres versions du POC ont une API parce que leur front
/// est une SPA decouplee qui parle en JSON.
///
/// La route reste pour `/up` et la supervision : savoir quelle version du
/// framework tourne sans ouvrir de session.
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
