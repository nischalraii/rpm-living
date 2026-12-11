//! The one money implementation on the server.
//!
//! Cart, checkout and order creation all call these functions. Values are
//! integer paisa; nothing here converts to rupees or floats.

use serde::Serialize;

use crate::config::shipping::Shipping;
use crate::models::DeliveryMethod;

/// What a cart line contributes to the subtotal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct OrderLine {
    pub unit_price_paisa: i64,
    pub quantity: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
}

/// `unit_price_paisa × quantity`, in paisa.
pub fn line_total_paisa(unit_price_paisa: i64, quantity: i64) -> i64 {
    unit_price_paisa * quantity
}

/// The sum of every line total.
pub fn subtotal_paisa(lines: &[OrderLine]) -> i64 {
    lines
        .iter()
        .map(|line| line_total_paisa(line.unit_price_paisa, line.quantity))
        .sum()
}

/// The delivery charge for a subtotal.
///
/// Standard delivery is free at or above the threshold; express is always the
/// flat express rate, because it is a premium service rather than a fallback.
pub fn shipping_paisa(subtotal_paisa: i64, method: DeliveryMethod) -> i64 {
    let config = laravel::config();
    let shipping = config.section::<Shipping>();

    match method {
        DeliveryMethod::Standard if subtotal_paisa >= shipping.free_threshold_paisa => 0,
        DeliveryMethod::Standard => shipping.standard_paisa,
        DeliveryMethod::Express => shipping.express_paisa,
    }
}

/// Subtotal, shipping and the total the customer pays.
pub fn totals(lines: &[OrderLine], method: DeliveryMethod) -> Totals {
    let subtotal_paisa = subtotal_paisa(lines);
    let shipping_paisa = shipping_paisa(subtotal_paisa, method);

    Totals {
        subtotal_paisa,
        shipping_paisa,
        total_paisa: subtotal_paisa + shipping_paisa,
    }
}
