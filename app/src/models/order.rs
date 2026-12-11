use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{DeliveryMethod, OrderItem, OrderStatus, PaymentKind, User};

#[model]
pub struct Order {
    pub id: i64,
    /// Null for guest checkout.
    pub user_id: Option<i64>,
    pub number: String,
    pub email: String,
    pub name: String,
    /// Delivery in Nepal runs on phone calls, so this is required.
    pub phone: String,
    pub address_line: String,
    pub city: String,
    pub zone: String,
    pub postal_code: Option<String>,
    pub delivery_method: DeliveryMethod,
    /// All three amounts are server-computed paisa: total = subtotal + shipping.
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
    #[default]
    pub currency: String,
    pub payment_method: PaymentKind,
    #[default]
    pub status: OrderStatus,
    /// eSewa `transaction_uuid` or Khalti `pidx`.
    pub gateway_ref: Option<String>,
    pub gateway_txn_id: Option<String>,
    pub paid_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many]
    pub items: HasMany<OrderItem>,
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            number: format!("RPM-2026-{:06}", fake.unique().number(1..=999_999)),
            email: fake.unique().email(),
            name: fake.name(),
            phone: fake.phone_number(),
            address_line: fake.street_address(),
            city: "Kathmandu",
            zone: "Bagmati",
            delivery_method: DeliveryMethod::Standard,
            subtotal_paisa: 0,
            shipping_paisa: 0,
            total_paisa: 0,
            payment_method: PaymentKind::Cod,
        })
    }
}
