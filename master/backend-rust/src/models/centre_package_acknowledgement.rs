use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct CentrePackageAcknowledgement {
    pub id: Uuid,
    pub package_id: Uuid,
    pub centre_id: Uuid,
    pub server_id: Option<Uuid>,
    pub content_sha256: Option<String>,
    pub verified: bool,
    /// How many times this centre has pulled/acked the package.
    pub pull_count: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
