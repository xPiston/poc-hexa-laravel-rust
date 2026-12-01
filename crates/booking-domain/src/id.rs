use crate::errors::DomainError;

/// Identifiants types du domaine.
///
/// POURQUOI un type dedie plutot qu'un simple String ?
///   - Type-safety : une fonction qui attend un `BookingId` ne peut PAS
///     recevoir un `ResourceId` par erreur, meme si les deux sont des UUID.
///     Le compilateur attrape la faute avant l'execution.
///   - Validation centralisee : un identifiant invalide ne peut jamais exister
///     en memoire (fail-fast a la construction, voir `parse`).
///
/// Les trois identifiants ont exactement la meme forme, et les versions Go et
/// PHP du POC ecrivent donc trois fois le meme code. Rust a une macro pour ca.
macro_rules! identifier {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Genere un nouvel identifiant.
            pub fn generate() -> Self {
                Self(uuid::Uuid::new_v4().to_string())
            }

            /// Valide une chaine et la transforme en identifiant.
            pub fn parse(value: &str) -> Result<Self, DomainError> {
                let value = value.trim();

                if !is_uuid_v4(value) {
                    return Err(DomainError::InvalidIdentifier {
                        kind: stringify!($name),
                        value: value.to_owned(),
                    });
                }

                Ok(Self(value.to_ascii_lowercase()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<$name> for String {
            fn from(id: $name) -> String {
                id.0
            }
        }
    };
}

identifier!(BookingId, "Identifie une reservation.");
identifier!(ResourceId, "Identifie une ressource reservable.");
identifier!(
    AttendeeId,
    "Identifie la personne qui reserve (participant).\n\nLe domaine ne connait PAS la notion de « compte utilisateur » : il ne\nmanipule qu'un identifiant opaque. Le mapping vers un compte applicatif\nest un detail d'infrastructure (voir `src/models/user.rs`)."
);

/// Un UUID v4 sous sa forme canonique a tirets, comme la regex de la version
/// Go. `Uuid::parse_str` accepte aussi les formes sans tirets et les
/// accolades : on refuse, pour que deux identifiants egaux s'ecrivent toujours
/// pareil en base.
fn is_uuid_v4(value: &str) -> bool {
    value.len() == 36 && uuid::Uuid::parse_str(value).is_ok_and(|uuid| uuid.get_version_num() == 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generated_identifier_parses_back() {
        let id = BookingId::generate();

        assert_eq!(BookingId::parse(id.as_str()), Ok(id));
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        let id = ResourceId::generate();
        let padded = format!("  {id}  ");

        assert_eq!(ResourceId::parse(&padded), Ok(id));
    }

    #[test]
    fn anything_but_a_hyphenated_uuid_v4_is_refused() {
        for value in [
            "",
            "not-an-uuid",
            "0bd3c2d4-5f64-11ee-9c3c-0242ac120002",   // v1
            "0bd3c2d45f644bb49c3c0242ac120002",       // sans tirets
            "{0bd3c2d4-5f64-4bb4-9c3c-0242ac120002}", // entre accolades
        ] {
            assert!(AttendeeId::parse(value).is_err(), "{value:?} aurait du etre refuse");
        }
    }

    #[test]
    fn the_identifier_type_is_part_of_the_error() {
        let error = BookingId::parse("nope").unwrap_err();

        assert_eq!(
            error,
            DomainError::InvalidIdentifier {
                kind: "BookingId",
                value: "nope".to_owned()
            }
        );
    }
}
