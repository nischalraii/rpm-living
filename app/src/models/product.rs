use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Category, ProductVariant};

#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub category: Category,
    pub description: String,
    /// Unit price in paisa (NPR × 100).
    pub price_paisa: i64,
    /// Stock for products sold without variants; ignored once variants exist.
    #[default]
    pub stock: i64,
    pub colorway: Option<String>,
    #[default]
    pub is_active: bool,
    pub featured_image_path: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub variants: HasMany<ProductVariant>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.sentence(),
            slug: fake.unique().slug(),
            category: Category::Gear,
            description: fake.paragraph(),
            price_paisa: fake.number(1_000..=200_000) * 100,
            featured_image_path: "products/placeholder.jpg",
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.is_active(false))
    }

    pub fn priced_at(self, price_paisa: i64) -> Self {
        self.state(move |product, _| product.price_paisa(price_paisa))
    }
}
