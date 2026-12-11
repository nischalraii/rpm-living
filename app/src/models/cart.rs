use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{CartLine, User};

#[model]
pub struct Cart {
    pub id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub lines: HasMany<CartLine>,
}

#[factory(Cart)]
pub struct CartFactory;

impl CartFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Cart> {
        create!(Cart { user: User::factory() })
    }
}
