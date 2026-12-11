use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct HeroSlide {
    pub id: i64,
    pub image_path: String,
    pub eyebrow: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    #[default]
    pub position: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(HeroSlide)]
pub struct HeroSlideFactory;

impl HeroSlideFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<HeroSlide> {
        create!(HeroSlide {
            image_path: "home/hero.jpg",
            eyebrow: Some("RPM LIVING"),
            title: fake.sentence(),
            subtitle: Some("PARTS. GEAR. EVERYTHING FOR THE RIDE."),
            cta_label: Some("Shop Now"),
            cta_url: Some("/shop"),
            position: 0,
            is_active: true,
        })
    }
}
