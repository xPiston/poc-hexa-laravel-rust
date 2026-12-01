use laravel::model::model;

/// Une LIGNE de la table `resources`.
#[model(table = "resources")]
pub struct ResourceRecord {
    pub id: String,
    pub name: String,
    pub capacity: i32,
}
