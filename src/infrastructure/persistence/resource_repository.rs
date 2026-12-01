use async_trait::async_trait;
use booking_domain::{PortError, PortResult, Resource, ResourceId, ResourceRepository};

use super::mapper::{to_resource, to_resources};
use crate::models::ResourceRecord;

/// L'implementation PostgreSQL du port `ResourceRepository`.
pub struct RecordResourceRepository;

#[async_trait]
impl ResourceRepository for RecordResourceRepository {
    async fn of_id(&self, id: &ResourceId) -> PortResult<Option<Resource>> {
        let record = ResourceRecord::find(id.as_str()).await.map_err(PortError::new)?;

        record.map(to_resource).transpose()
    }

    async fn all(&self) -> PortResult<Vec<Resource>> {
        let records = ResourceRecord::query()
            .order_by(ResourceRecord::name)
            .get()
            .await
            .map_err(PortError::new)?;

        to_resources(records)
    }
}
