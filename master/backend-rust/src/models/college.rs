use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::CollegeUser;

#[model]
pub struct College {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub slug: String,
    pub status: String,
    pub short_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub settings: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "college_id")]
    pub memberships: HasMany<CollegeUser>,
}

#[factory(College)]
pub struct CollegeFactory;

impl CollegeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<College> {
        let code = fake.unique().alphanumeric(3).to_ascii_uppercase();
        let name = format!("{} College", fake.company());
        let slug = code.to_ascii_lowercase();
        create!(College {
            id: laravel::str::uuid7(),
            code,
            name,
            slug,
            status: "active",
            short_name: None::<String>,
            email: None::<String>,
            phone: None::<String>,
            website: None::<String>,
            country: None::<String>,
            city: None::<String>,
            address: None::<String>,
            settings: None::<Json<Value>>,
        })
    }
}
