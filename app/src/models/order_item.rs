use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::{Order, Product, ProductVariant};

/// A line on an order. Names and prices are snapshots: editing a product later
/// must not rewrite an order that has already been placed.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    /// Null once the product is deleted; `product_name` keeps the line readable.
    pub product_id: Option<i64>,
    pub variant_id: Option<i64>,
    pub product_name: String,
    pub variant_label: Option<String>,
    pub unit_price_paisa: i64,
    pub quantity: i64,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
    #[belongs_to]
    pub variant: BelongsTo<Option<ProductVariant>>,
}

#[factory(OrderItem)]
pub struct OrderItemFactory;

impl OrderItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<OrderItem> {
        create!(OrderItem {
            order: Order::factory(),
            product: Product::factory(),
            product_name: fake.sentence(),
            unit_price_paisa: fake.number(1_000..=200_000) * 100,
            quantity: fake.number(1..=3),
        })
    }
}
