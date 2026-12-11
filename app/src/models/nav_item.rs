use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::NavAudience;

#[model]
pub struct NavItem {
    pub id: i64,
    pub label: String,
    pub url: String,
    #[default]
    pub audience: NavAudience,
    #[default]
    pub position: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(NavItem)]
pub struct NavItemFactory;

impl NavItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<NavItem> {
        create!(NavItem {
            label: fake.word(),
            url: "/shop",
            audience: NavAudience::All,
            position: 0,
            is_active: true,
        })
    }
}
