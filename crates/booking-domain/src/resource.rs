use crate::errors::DomainError;
use crate::id::ResourceId;

/// Une ressource reservable (salle, praticien, materiel...). Entite de
/// reference.
///
/// `capacity` = nombre de reservations confirmees pouvant coexister sur des
/// creneaux qui se chevauchent. Une salle de reunion classique a une capacite
/// de 1 ; un court de tennis partageable, un open space, etc. peuvent avoir N.
/// Ce parametre garde le domaine GENERIQUE (l'un des objectifs du POC).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    id: ResourceId,
    name: String,
    capacity: u32,
}

impl Resource {
    pub fn new(id: ResourceId, name: &str, capacity: u32) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::EmptyResourceName);
        }
        if capacity < 1 {
            return Err(DomainError::InvalidResourceCapacity);
        }

        Ok(Self {
            id,
            name: name.to_owned(),
            capacity,
        })
    }

    pub fn id(&self) -> &ResourceId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resource_needs_a_name_and_a_capacity() {
        assert_eq!(
            Resource::new(ResourceId::generate(), "   ", 1),
            Err(DomainError::EmptyResourceName)
        );
        assert_eq!(
            Resource::new(ResourceId::generate(), "Salle Everest", 0),
            Err(DomainError::InvalidResourceCapacity)
        );

        let resource = Resource::new(ResourceId::generate(), "Salle Everest", 1).unwrap();
        assert_eq!(resource.name(), "Salle Everest");
        assert_eq!(resource.capacity(), 1);
    }
}
