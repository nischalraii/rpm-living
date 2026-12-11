use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Cart, Product, ProductVariant};

#[model]
pub struct CartLine {
    pub id: i64,
    pub cart_id: i64,
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub quantity: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub cart: BelongsTo<Cart>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub variant: BelongsTo<Option<ProductVariant>>,
}

#[factory(CartLine)]
pub struct CartLineFactory;

impl CartLineFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<CartLine> {
        create!(CartLine {
            cart: Cart::factory(),
            product: Product::factory(),
            variant_id: None::<i64>,
            quantity: 1,
        })
    }
}
