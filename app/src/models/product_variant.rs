use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::{Product, Size};

#[model]
pub struct ProductVariant {
    pub id: i64,
    pub product_id: i64,
    pub size: Size,
    #[default]
    pub stock: i64,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(ProductVariant)]
pub struct ProductVariantFactory;

impl ProductVariantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductVariant> {
        create!(ProductVariant {
            product: Product::factory(),
            size: Size::M,
            stock: fake.number(0..=20),
        })
    }

    pub fn size(self, size: Size) -> Self {
        self.state(move |variant, _| variant.size(size))
    }
}
