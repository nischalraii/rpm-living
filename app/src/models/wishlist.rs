use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Product, User};

#[model]
pub struct Wishlist {
    pub id: i64,
    pub user_id: i64,
    pub product_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(Wishlist)]
pub struct WishlistFactory;

impl WishlistFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Wishlist> {
        create!(Wishlist {
            user: User::factory(),
            product: Product::factory(),
        })
    }
}
