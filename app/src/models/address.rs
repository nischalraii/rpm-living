use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Address {
    pub id: i64,
    pub user_id: i64,
    pub label: String,
    pub recipient: String,
    pub phone: String,
    pub address_line: String,
    pub city: String,
    pub zone: String,
    pub postal_code: Option<String>,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Address)]
pub struct AddressFactory;

impl AddressFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Address> {
        create!(Address {
            user: User::factory(),
            label: "Home",
            recipient: fake.name(),
            phone: fake.phone_number(),
            address_line: fake.street_address(),
            city: fake.city(),
            zone: fake.state(),
            postal_code: Some(fake.postal_code()),
        })
    }
}
