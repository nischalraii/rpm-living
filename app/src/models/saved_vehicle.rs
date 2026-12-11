use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct SavedVehicle {
    pub id: i64,
    pub user_id: i64,
    pub make_model: String,
    pub year: Option<i32>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(SavedVehicle)]
pub struct SavedVehicleFactory;

impl SavedVehicleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SavedVehicle> {
        create!(SavedVehicle {
            user: User::factory(),
            make_model: "RE Continental GT 650",
            year: Some(fake.number(2000..=2026)),
            notes: None,
        })
    }
}
