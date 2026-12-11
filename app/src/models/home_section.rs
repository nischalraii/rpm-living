use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Category, HomeSectionKind, ProductSource};

#[model]
pub struct HomeSection {
    pub id: i64,
    pub kind: HomeSectionKind,
    pub title: Option<String>,
    pub eyebrow: Option<String>,
    #[default]
    pub position: i64,
    #[default]
    pub is_active: bool,
    pub product_source: Option<ProductSource>,
    pub category: Option<Category>,
    pub product_ids: Option<String>,
    pub limit: Option<i64>,
    pub text: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(HomeSection)]
pub struct HomeSectionFactory;

impl HomeSectionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<HomeSection> {
        create!(HomeSection {
            kind: HomeSectionKind::TextBlock,
            title: Some("Welcome"),
            eyebrow: None::<String>,
            position: 0,
            is_active: true,
            product_source: None::<ProductSource>,
            category: None::<Category>,
            product_ids: None::<String>,
            limit: None::<i64>,
            text: Some("Plain text from the factory."),
            cta_label: None::<String>,
            cta_url: None::<String>,
        })
    }
}
