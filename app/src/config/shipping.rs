use laravel::config::Section;

/// Delivery charges, in paisa. Defaults follow the prototype: express courier
/// is NPR 2,700, and standard delivery is free from NPR 50,000.
#[derive(Clone, Debug, Section)]
pub struct Shipping {
    #[env("SHIPPING_STANDARD_PAISA", default = 25000)]
    pub standard_paisa: i64,

    #[env("SHIPPING_EXPRESS_PAISA", default = 270000)]
    pub express_paisa: i64,

    #[env("FREE_SHIPPING_THRESHOLD_PAISA", default = 5000000)]
    pub free_threshold_paisa: i64,
}
