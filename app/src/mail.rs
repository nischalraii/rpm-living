//! Emails queued after an order is paid: the customer's receipt and the
//! admin's new-order notice. Both are built from snapshots on the order, so a
//! later product edit cannot rewrite what the customer was charged.

use laravel::mail::{Mailable, Message};

use crate::models::{Order, OrderItem};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptItem {
    pub name: String,
    pub variant: Option<String>,
    pub quantity: i64,
    pub unit_price_paisa: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptData {
    pub number: String,
    pub email: String,
    pub name: String,
    pub phone: String,
    pub address: String,
    pub payment_method: &'static str,
    pub delivery_method: &'static str,
    pub items: Vec<ReceiptItem>,
    pub subtotal_paisa: i64,
    pub shipping_paisa: i64,
    pub total_paisa: i64,
}

impl ReceiptData {
    pub fn from_order(order: &Order, items: &[OrderItem]) -> Self {
        Self {
            number: order.number.clone(),
            email: order.email.clone(),
            name: order.name.clone(),
            phone: order.phone.clone(),
            address: format!(
                "{}, {}, {}{}",
                order.address_line,
                order.city,
                order.zone,
                order
                    .postal_code
                    .as_ref()
                    .map(|code| format!(" {code}"))
                    .unwrap_or_default()
            ),
            payment_method: order.payment_method.label(),
            delivery_method: match order.delivery_method {
                crate::models::DeliveryMethod::Standard => "Standard Delivery",
                crate::models::DeliveryMethod::Express => "Kathmandu Valley Express Courier",
            },
            items: items
                .iter()
                .map(|item| ReceiptItem {
                    name: item.product_name.clone(),
                    variant: item.variant_label.clone(),
                    quantity: item.quantity,
                    unit_price_paisa: item.unit_price_paisa,
                })
                .collect(),
            subtotal_paisa: order.subtotal_paisa,
            shipping_paisa: order.shipping_paisa,
            total_paisa: order.total_paisa,
        }
    }

    fn line_total_paisa(&self, item: &ReceiptItem) -> i64 {
        item.unit_price_paisa * item.quantity
    }
}

pub struct OrderReceipt {
    pub data: ReceiptData,
}

impl Mailable for OrderReceipt {
    fn build(&self) -> laravel::Result<Message> {
        let data = &self.data;

        Ok(Message::new()
            .subject(format!("Order {} confirmed — RPM LIVING", data.number))
            .html(html_receipt(data))
            .text(text_receipt(data)))
    }
}

pub struct AdminOrderNotice {
    pub data: ReceiptData,
}

impl Mailable for AdminOrderNotice {
    fn build(&self) -> laravel::Result<Message> {
        let data = &self.data;

        Ok(Message::new()
            .subject(format!("New paid order {} — {}", data.number, npr(data.total_paisa)))
            .html(html_admin(data))
            .text(text_admin(data)))
    }
}

fn items_text(data: &ReceiptData) -> String {
    data.items
        .iter()
        .map(|item| {
            let variant = item
                .variant
                .as_ref()
                .map(|variant| format!(" ({variant})"))
                .unwrap_or_default();

            format!(
                "- {}{} x{} — {}",
                item.name,
                variant,
                item.quantity,
                npr(data.line_total_paisa(item))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn totals_text(data: &ReceiptData) -> String {
    let shipping = if data.shipping_paisa == 0 {
        "FREE".to_string()
    } else {
        npr(data.shipping_paisa)
    };

    format!(
        "Subtotal: {}\nDelivery: {}\nTotal: {}",
        npr(data.subtotal_paisa),
        shipping,
        npr(data.total_paisa)
    )
}

fn text_receipt(data: &ReceiptData) -> String {
    format!(
        "Thank you, {}.\n\nYour order {} has been paid and registered.\n\n{}\n\n{}\n\nDelivering to:\n{}\n{}\n{}\n\nPayment: {}\nDelivery: {}\n\nQuestions? Reply to this email or call +977 1 4410000.\n\nRPM LIVING\nKathmandu • Nepal",
        data.name,
        data.number,
        items_text(data),
        totals_text(data),
        data.name,
        data.address,
        data.phone,
        data.payment_method,
        data.delivery_method
    )
}

fn text_admin(data: &ReceiptData) -> String {
    format!(
        "Order {} is paid.\n\nCustomer: {} <{}> {}\nDelivering to: {}\nPayment: {}\nDelivery: {}\n\n{}\n\n{}",
        data.number,
        data.name,
        data.email,
        data.phone,
        data.address,
        data.payment_method,
        data.delivery_method,
        items_text(data),
        totals_text(data)
    )
}

fn html_receipt(data: &ReceiptData) -> String {
    let total_rows = html_totals(data);

    format!(
        "<html><body style=\"font-family:Helvetica,Arial,sans-serif;color:#211f1a;background:#faf9f5;padding:24px\">\
         <h1 style=\"font-size:20px;text-transform:uppercase;letter-spacing:2px\">RPM LIVING</h1>\
         <p>Thank you, {name}.</p>\
         <p>Your order <strong>{number}</strong> has been paid and registered with our Kathmandu Valley dispatch team.</p>\
         <table style=\"border-collapse:collapse;width:100%;max-width:560px;margin:16px 0\">{items}</table>\
         <table style=\"border-collapse:collapse;width:100%;max-width:560px\">{total_rows}</table>\
         <h2 style=\"font-size:14px;text-transform:uppercase;margin-top:24px\">Delivering To</h2>\
         <p>{name}<br>{address}<br>{phone}</p>\
         <p><strong>Payment:</strong> {payment}<br><strong>Delivery:</strong> {delivery}</p>\
         <p style=\"color:#6b6860;font-size:12px\">Questions? Reply to this email or call +977 1 4410000.</p>\
         </body></html>",
        name = escape(&data.name),
        number = escape(&data.number),
        items = html_items(data),
        total_rows = total_rows,
        address = escape(&data.address),
        phone = escape(&data.phone),
        payment = escape(data.payment_method),
        delivery = escape(data.delivery_method),
    )
}

fn html_admin(data: &ReceiptData) -> String {
    format!(
        "<html><body style=\"font-family:Helvetica,Arial,sans-serif;color:#211f1a\">\
         <h1 style=\"font-size:18px\">New paid order {number}</h1>\
         <p>Customer: {name} &lt;{email}&gt; {phone}<br>Delivering to: {address}<br>Payment: {payment}<br>Delivery: {delivery}</p>\
         <table style=\"border-collapse:collapse;width:100%;max-width:560px\">{items}</table>\
         <table style=\"border-collapse:collapse;width:100%;max-width:560px\">{total_rows}</table>\
         </body></html>",
        number = escape(&data.number),
        name = escape(&data.name),
        email = escape(&data.email),
        phone = escape(&data.phone),
        address = escape(&data.address),
        payment = escape(data.payment_method),
        delivery = escape(data.delivery_method),
        items = html_items(data),
        total_rows = html_totals(data),
    )
}

fn html_items(data: &ReceiptData) -> String {
    data.items
        .iter()
        .map(|item| {
            let variant = item
                .variant
                .as_ref()
                .map(|variant| format!(" <span style=\"color:#6b6860\">({})</span>", escape(variant)))
                .unwrap_or_default();

            format!(
                "<tr>\
                 <td style=\"padding:6px 0;border-bottom:1px solid #e5e3dd\">{} {} × {}</td>\
                 <td style=\"padding:6px 0;border-bottom:1px solid #e5e3dd;text-align:right\">{}</td>\
                 </tr>",
                escape(&item.name),
                variant,
                item.quantity,
                npr(data.line_total_paisa(item))
            )
        })
        .collect()
}

fn html_totals(data: &ReceiptData) -> String {
    let shipping = if data.shipping_paisa == 0 {
        "FREE".to_string()
    } else {
        npr(data.shipping_paisa)
    };

    format!(
        "<tr><td style=\"padding:4px 0\">Subtotal</td><td style=\"text-align:right\">{}</td></tr>\
         <tr><td style=\"padding:4px 0\">Delivery</td><td style=\"text-align:right\">{}</td></tr>\
         <tr><td style=\"padding:8px 0;font-weight:bold;border-top:1px solid #e5e3dd\">Total</td>\
         <td style=\"padding:8px 0;font-weight:bold;border-top:1px solid #e5e3dd;text-align:right\">{}</td></tr>",
        npr(data.subtotal_paisa),
        shipping,
        npr(data.total_paisa)
    )
}

/// `6_100_000` → `NPR 61,000`. Display only; stored money stays in paisa.
pub fn npr(paisa: i64) -> String {
    let rupees = paisa / 100;
    let mut digits = rupees.abs().to_string();
    let mut grouped = String::new();

    while digits.len() > 3 {
        let split = digits.len() - 3;
        let group = digits.split_off(split);
        grouped = format!(",{group}{grouped}");
    }

    format!("NPR {}{digits}{grouped}", if rupees < 0 { "-" } else { "" })
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
