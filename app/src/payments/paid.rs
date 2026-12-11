//! The one transition from an unpaid order to a paid one.
//!
//! Checkout's verified eSewa/Khalti returns call it now; stage 07's COD admin
//! action calls the same function. Status and stock change together, and a
//! second call for an already-paid order changes nothing.

use laravel::model::update;

use crate::config::services::StoreAdmin;
use crate::mail::{AdminOrderNotice, OrderReceipt, ReceiptData};
use crate::models::{Order, OrderItem, OrderStatus, Product, ProductVariant};

#[derive(Debug)]
pub struct PaidOrder {
    pub order: Order,
    /// True when the order was already paid, so nothing else was touched.
    pub already_paid: bool,
}

/// Mark an order paid, decrement its stock, and queue the receipt.
///
/// Returns an error when stock can no longer cover the order; the transaction
/// rolls back, so neither the status nor any stock changes.
pub async fn mark_paid(order_id: i64, gateway_txn_id: Option<String>) -> laravel::Result<PaidOrder> {
    let (order, already_paid) = laravel::db::transaction(async |_tx| {
        let order = Order::query().find_or_fail(order_id).await?;

        if matches!(order.status, OrderStatus::Paid | OrderStatus::Fulfilled) {
            return Ok((order, true));
        }

        if order.status == OrderStatus::Cancelled {
            return Err(laravel::Error::msg("a cancelled order cannot be paid"));
        }

        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .get()
            .await?;

        for item in &items {
            let affected = if let Some(variant_id) = item.variant_id {
                ProductVariant::query()
                    .filter(ProductVariant::id.eq(variant_id))
                    .filter(ProductVariant::stock.ge(item.quantity))
                    .decrement(ProductVariant::stock, item.quantity)
                    .await?
            } else if let Some(product_id) = item.product_id {
                Product::query()
                    .filter(Product::id.eq(product_id))
                    .filter(Product::stock.ge(item.quantity))
                    .decrement(Product::stock, item.quantity)
                    .await?
            } else {
                // The product was deleted after the order; its snapshot stays
                // readable, but there is no stock row left to decrement.
                1
            };

            if affected == 0 {
                return Err(laravel::Error::msg(format!(
                    "not enough stock left for {}",
                    item.product_name
                )));
            }
        }

        let mut order = Order::query().find_or_fail(order_id).await?;
        update!(order {
            status: OrderStatus::Paid,
            paid_at: Some(laravel::now()),
            gateway_txn_id: gateway_txn_id.clone(),
        })
        .await?;

        Ok((order, false))
    })
    .await?;

    if !already_paid {
        if let Err(error) = queue_receipts(&order).await {
            // Mail is queued after the money is banked; a failure here must not
            // undo a paid order.
            tracing::error!(order = %order.number, %error, "paid order receipt could not be queued");
        }
    }

    Ok(PaidOrder { order, already_paid })
}

async fn queue_receipts(order: &Order) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;
    let data = ReceiptData::from_order(order, &items);

    laravel::mail::to(order.email.as_str())
        .queue(OrderReceipt { data: data.clone() })
        .await?;

    let config = laravel::config();
    let admin = config.section::<StoreAdmin>().email.clone();

    laravel::mail::to(admin.as_str())
        .queue(AdminOrderNotice { data })
        .await?;

    Ok(())
}
