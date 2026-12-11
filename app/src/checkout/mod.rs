//! Between the cart and the order: the delivery details a customer enters,
//! kept in the session until checkout writes the order.

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::DeliveryMethod;

pub const SESSION_KEY: &str = "checkout";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Delivery {
    pub label: String,
    pub recipient: String,
    /// Required for the receipt; guests have no account to read it from.
    pub email: String,
    pub phone: String,
    pub address_line: String,
    pub city: String,
    pub zone: String,
    pub postal_code: Option<String>,
    pub delivery_method: DeliveryMethod,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Checkout {
    pub delivery: Delivery,
    pub payment_method: crate::models::PaymentKind,
}

pub fn delivery(session: &Session) -> Option<Delivery> {
    session.get(SESSION_KEY)
}

pub fn store_delivery(session: &Session, delivery: &Delivery) {
    session.put(SESSION_KEY, delivery.clone());
}

pub fn clear(session: &Session) {
    session.forget(SESSION_KEY);
}

/// Address zones offered at checkout, from the prototype's Kathmandu/Lalitpur/Pokhara set.
pub fn zones() -> Vec<&'static str> {
    vec![
        "Kathmandu Metro",
        "Lalitpur Urban",
        "Bhaktapur",
        "Pokhara Valley",
        "Bagmati Province",
        "Other / Nationwide",
    ]
}
