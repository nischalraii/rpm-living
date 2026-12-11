pub mod totals;

pub use totals::{OrderLine, Totals, line_total_paisa, shipping_paisa, subtotal_paisa, totals};

use laravel::time::Dates;

use crate::models::Order;

/// The next unused `RPM-YYYY-NNNNNN` order number.
///
/// Sequence is derived from the order count, then checked so a gap or a
/// concurrent insert cannot produce a duplicate. `orders.number` is unique, so
/// a collision would otherwise fail the insert rather than the customer.
pub async fn next_number() -> laravel::Result<String> {
    let year = laravel::now().format("%Y").to_string();
    let mut sequence = Order::query().count().await? + 1;

    loop {
        let number = format!("RPM-{year}-{sequence:06}");

        let taken = Order::query().filter(Order::number.eq(number.as_str())).count().await?;

        if taken == 0 {
            return Ok(number);
        }

        sequence += 1;
    }
}
