use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Le compte applicatif. C'est l'infrastructure, pas le domaine.
///
/// `attendee_id` est le seul champ qui regarde vers l'hexagone : l'adapter
/// HTTP le lit sur l'utilisateur connecte et le passe aux use cases sous forme
/// de chaine. Le domaine ne sait donc rien des comptes, des mots de passe ni
/// des sessions — et c'est ce qui lui permet d'etre teste sans aucun des
/// trois.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub attendee_id: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            attendee_id: booking_domain::AttendeeId::generate().to_string(),
        })
    }
}
