use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{PaymentMethodKind, User};

/// A saved method shown at checkout. Never a card number: `masked_ref` holds a
/// label such as `•••• 4821` or a wallet id.
#[model]
pub struct PaymentMethod {
    pub id: i64,
    pub user_id: i64,
    pub kind: PaymentMethodKind,
    pub label: String,
    pub masked_ref: Option<String>,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(PaymentMethod)]
pub struct PaymentMethodFactory;

impl PaymentMethodFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PaymentMethod> {
        create!(PaymentMethod {
            user: User::factory(),
            kind: PaymentMethodKind::Esewa,
            label: "eSewa wallet",
            masked_ref: Some(fake.phone_number()),
        })
    }
}
