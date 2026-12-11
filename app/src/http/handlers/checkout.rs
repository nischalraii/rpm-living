//! The three checkout steps and the hand-off to a payment gateway.
//!
//! Step 1 collects the delivery address, step 2 the delivery method, step 3 the
//! payment method and the final review. Nothing money-related is read from the
//! request: every total is recomputed from the database and the configured
//! shipping rates before the order is written.

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::cart::{self, CartView, Principal};
use crate::checkout::{self, Delivery};
use crate::config::shipping::Shipping;
use crate::models::{Address, DeliveryMethod, Order, OrderItem, OrderStatus, PaymentKind, User};
use crate::orders::totals;
use crate::payments::verify::{ReturnParams, Verification};
use crate::payments::{self, PaymentInitiation, ReturnUrls};

#[laravel::input]
struct DeliveryInput {
    label: Option<String>,
    recipient: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    address_line: Option<String>,
    city: Option<String>,
    zone: Option<String>,
    postal_code: Option<String>,
}

#[laravel::input]
struct DeliveryMethodInput {
    delivery_method: DeliveryMethod,
}

#[laravel::input]
struct PaymentInput {
    payment_method: PaymentKind,
}

#[laravel::query]
pub struct ReturnQuery {
    /// COD and the fake gateway redirect with the order number.
    order: Option<String>,
    /// eSewa's Base64 result bundle.
    data: Option<String>,
    /// Khalti's payment id and callback status.
    pidx: Option<String>,
    status: Option<String>,
}

#[derive(Serialize)]
pub struct ShippingRates {
    pub standard_paisa: i64,
    pub express_paisa: i64,
    pub free_threshold_paisa: i64,
}

/// What the return page shows about an order, without exposing the model.
#[derive(Serialize)]
pub struct OrderReceipt {
    pub number: String,
    pub total_paisa: i64,
    pub payment_method: PaymentKind,
    pub status: OrderStatus,
}

fn trimmed(value: Option<String>) -> String {
    value.unwrap_or_default().trim().to_string()
}

fn rates() -> ShippingRates {
    let config = laravel::config();
    let shipping = config.section::<Shipping>();

    ShippingRates {
        standard_paisa: shipping.standard_paisa,
        express_paisa: shipping.express_paisa,
        free_threshold_paisa: shipping.free_threshold_paisa,
    }
}

/// A signed-in customer's saved address, offered at checkout. The default
/// is first so the customer can accept it with one click; every field
/// stays editable in the form.
#[derive(Serialize)]
pub struct SavedAddressView {
    pub id: i64,
    pub label: String,
    pub recipient: String,
    pub phone: String,
    pub address_line: String,
    pub city: String,
    pub zone: String,
    pub postal_code: Option<String>,
    pub is_default: bool,
}

/// The signed-in customer's profile details, used to prefill the receipt
/// email, name, and phone when no saved address covers them.
#[derive(Serialize)]
pub struct AccountPrefill {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
}

/// Load the cart for a checkout page, dropping stale lines the same way the
/// cart page does. Returns `None` when the cart is empty.
async fn checkout_cart(principal: &Principal, session: &Session) -> laravel::Result<Option<CartView>> {
    let raw = cart::read_for(principal, session).await?;
    let (view, kept) = cart::resolve(&raw).await?;

    if kept.len() != raw.len() {
        cart::write_for(principal, session, &kept).await?;
    }

    Ok((!view.lines.is_empty()).then_some(view))
}

/// Saved addresses for a member (empty for a guest), default address first.
async fn saved_addresses(user_id: Option<i64>) -> laravel::Result<Vec<SavedAddressView>> {
    let Some(user_id) = user_id else {
        return Ok(Vec::new());
    };

    let mut addresses = Address::query()
        .filter(Address::user_id.eq(user_id))
        .order_by(Address::is_default.desc())
        .order_by(Address::created_at)
        .get()
        .await?;
    addresses.sort_by_key(|address| !address.is_default);

    Ok(addresses
        .into_iter()
        .map(|address| SavedAddressView {
            id: address.id,
            label: address.label,
            recipient: address.recipient,
            phone: address.phone,
            address_line: address.address_line,
            city: address.city,
            zone: address.zone,
            postal_code: address.postal_code,
            is_default: address.is_default,
        })
        .collect())
}

pub async fn delivery_form(session: Session, request: Request) -> laravel::Result<Response> {
    let principal = Principal::from_request(&request).await?;
    let account_user = request.user::<User>().await?;
    // Prefill is a customer convenience (stage 14, D15): an admin never
    // reaches this page (`RejectAdminBuyer`), and if one somehow did,
    // they still get no saved addresses or profile prefill.
    let is_customer = account_user.as_ref().is_some_and(|user| !user.is_admin);
    let account = account_user
        .as_ref()
        .filter(|user| !user.is_admin)
        .map(|user| AccountPrefill {
            name: user.name.clone(),
            email: user.email.clone(),
            phone: user.phone.clone(),
        });
    let saved = if is_customer {
        saved_addresses(principal.user_id()).await?
    } else {
        Vec::new()
    };

    let Some(cart) = checkout_cart(&principal, &session).await? else {
        return Ok(Redirect::to("/cart").into_response());
    };

    Ok(inertia::render(
        "CheckoutDelivery",
        props! {
            cart,
            delivery => checkout::delivery(&session),
            zones => checkout::zones(),
            saved_addresses => saved,
            account,
            checkout_error => session.get::<String>("checkout_error"),
        },
    )
    .into_response())
}

pub async fn store_delivery(session: Session, request: Request) -> laravel::Result<Redirect> {
    let input: DeliveryInput = request.parse()?;

    let recipient = trimmed(input.recipient);
    let email = trimmed(input.email);
    let phone = trimmed(input.phone);
    let address_line = trimmed(input.address_line);
    let city = trimmed(input.city);
    let zone = trimmed(input.zone);
    let postal_code = trimmed(input.postal_code);
    let label = match trimmed(input.label) {
        label if label.is_empty() => "Home".to_string(),
        label => label,
    };

    let error = if recipient.is_empty() {
        Some("Enter the recipient's name.")
    } else if !email.contains('@') || !email.split('@').nth(1).is_some_and(|domain| domain.contains('.')) {
        Some("Enter a valid email address for the receipt.")
    } else if phone.chars().filter(char::is_ascii_digit).count() < 7 {
        Some("Enter a phone number we can reach on delivery.")
    } else if address_line.is_empty() {
        Some("Enter the delivery address.")
    } else if city.is_empty() || zone.is_empty() {
        Some("Choose a city and zone.")
    } else {
        None
    };

    if let Some(error) = error {
        session.flash("checkout_error", error);
        return Ok(Redirect::to("/checkout/delivery"));
    }

    let delivery_method = checkout::delivery(&session)
        .map(|delivery| delivery.delivery_method)
        .unwrap_or(DeliveryMethod::Standard);

    checkout::store_delivery(
        &session,
        &Delivery {
            label,
            recipient,
            email,
            phone,
            address_line,
            city,
            zone,
            postal_code: (!postal_code.is_empty()).then_some(postal_code),
            delivery_method,
        },
    );

    Ok(Redirect::to("/checkout/delivery-method"))
}

pub async fn delivery_method_form(session: Session, request: Request) -> laravel::Result<Response> {
    let principal = Principal::from_request(&request).await?;
    let Some(delivery) = checkout::delivery(&session) else {
        return Ok(Redirect::to("/checkout/delivery").into_response());
    };

    let Some(cart) = checkout_cart(&principal, &session).await? else {
        return Ok(Redirect::to("/cart").into_response());
    };

    Ok(inertia::render(
        "CheckoutDeliveryMethod",
        props! {
            cart,
            delivery,
            rates => rates(),
            checkout_error => session.get::<String>("checkout_error"),
        },
    )
    .into_response())
}

pub async fn store_delivery_method(session: Session, request: Request) -> laravel::Result<Redirect> {
    let input: DeliveryMethodInput = request.parse()?;

    let Some(mut delivery) = checkout::delivery(&session) else {
        return Ok(Redirect::to("/checkout/delivery"));
    };

    delivery.delivery_method = input.delivery_method;
    checkout::store_delivery(&session, &delivery);

    Ok(Redirect::to("/checkout/payment"))
}

pub async fn payment_form(session: Session, request: Request) -> laravel::Result<Response> {
    let principal = Principal::from_request(&request).await?;
    let Some(delivery) = checkout::delivery(&session) else {
        return Ok(Redirect::to("/checkout/delivery").into_response());
    };

    let Some(cart) = checkout_cart(&principal, &session).await? else {
        return Ok(Redirect::to("/cart").into_response());
    };

    let order_lines = cart
        .lines
        .iter()
        .map(|line| totals::OrderLine {
            unit_price_paisa: line.unit_price_paisa,
            quantity: line.quantity,
        })
        .collect::<Vec<_>>();
    let totals = totals::totals(&order_lines, delivery.delivery_method);

    Ok(inertia::render(
        "CheckoutPayment",
        props! {
            cart,
            delivery,
            totals,
            checkout_error => session.get::<String>("checkout_error"),
        },
    )
    .into_response())
}

/// Write the order and its item snapshots, then start the payment.
///
/// The order is `pending` in every case: the wallets only become `paid` after
/// stage 06 verifies them server-to-server.
pub async fn confirm(session: Session, request: Request) -> laravel::Result<Response> {
    // A signed-in customer's order belongs to their account history; a
    // guest checkout stays unlinked (user_id null) as before.
    let principal = Principal::from_request(&request).await?;
    let user_id = principal.user_id();
    let input: PaymentInput = request.parse()?;

    let Some(delivery) = checkout::delivery(&session) else {
        return Ok(Redirect::to("/checkout/delivery").into_response());
    };

    let raw = cart::read_for(&principal, &session).await?;
    let (cart, kept) = cart::resolve(&raw).await?;

    if cart.lines.is_empty() {
        session.flash("checkout_error", "Your cart is empty.");
        return Ok(Redirect::to("/cart").into_response());
    }

    if kept.len() != raw.len() || cart.notices.iter().any(|notice| notice.contains("Only")) {
        cart::write_for(&principal, &session, &kept).await?;
        session.flash(
            "checkout_error",
            "Some items changed availability. Review your cart before checking out.",
        );
        return Ok(Redirect::to("/cart").into_response());
    }

    let order_lines = cart
        .lines
        .iter()
        .map(|line| totals::OrderLine {
            unit_price_paisa: line.unit_price_paisa,
            quantity: line.quantity,
        })
        .collect::<Vec<_>>();
    let totals = totals::totals(&order_lines, delivery.delivery_method);

    let number = crate::orders::next_number().await?;
    let gateway_ref = match input.payment_method {
        // eSewa's signed set names the transaction before it starts.
        PaymentKind::Esewa => Some(number.clone()),
        _ => None,
    };

    let delivery_for_order = delivery.clone();
    let number_for_order = number.clone();

    let order = laravel::db::transaction(async |_tx| {
        let order = create!(Order {
            user_id,
            number: number_for_order.clone(),
            email: delivery_for_order.email.clone(),
            name: delivery_for_order.recipient.clone(),
            phone: delivery_for_order.phone.clone(),
            address_line: delivery_for_order.address_line.clone(),
            city: delivery_for_order.city.clone(),
            zone: delivery_for_order.zone.clone(),
            postal_code: delivery_for_order.postal_code.clone(),
            delivery_method: delivery_for_order.delivery_method,
            subtotal_paisa: totals.subtotal_paisa,
            shipping_paisa: totals.shipping_paisa,
            total_paisa: totals.total_paisa,
            payment_method: input.payment_method,
            gateway_ref: gateway_ref.clone(),
        })
        .await?;

        for line in &cart.lines {
            create!(OrderItem {
                order_id: order.id,
                product_id: Some(line.product_id),
                variant_id: line.variant_id,
                product_name: line.name.clone(),
                variant_label: line.size.as_ref().map(|size| format!("Size {size}")),
                unit_price_paisa: line.unit_price_paisa,
                quantity: line.quantity,
            })
            .await?;
        }

        Ok(order)
    })
    .await?;

    let base = laravel::config().app.url.clone();
    let returns = ReturnUrls {
        success: format!("{base}/checkout/success"),
        failure: format!("{base}/checkout/failure"),
    };

    let initiation = payments::gateway_for(input.payment_method)
        .initiate(&order, &returns)
        .await?;

    cart::write_for(&principal, &session, &[]).await?;
    checkout::clear(&session);

    match initiation {
        PaymentInitiation::Cod => Ok(Redirect::to(format!("/checkout/success?order={}", order.number)).into_response()),
        PaymentInitiation::Form { action, fields } => {
            Ok(inertia::render("CheckoutGateway", props! { action, fields }).into_response())
        }
        PaymentInitiation::Redirect { url, reference } => {
            // eSewa's transaction_uuid was stored before initiation; Khalti's
            // pidx only exists once the payment has been created.
            if input.payment_method == PaymentKind::Khalti {
                if let Some(reference) = reference {
                    let mut stored = Order::query().find_or_fail(order.id).await?;
                    update!(stored {
                        gateway_ref: Some(reference)
                    })
                    .await?;
                }
            }

            Ok(Redirect::to(url).into_response())
        }
    }
}

fn receipt(order: Option<Order>) -> Option<OrderReceipt> {
    order.map(|order| OrderReceipt {
        number: order.number,
        total_paisa: order.total_paisa,
        payment_method: order.payment_method,
        status: order.status,
    })
}

fn return_page(outcome: &str, order: Option<Order>, message: Option<String>) -> Page {
    inertia::render(
        "CheckoutReturn",
        props! {
            outcome => outcome.to_string(),
            order => receipt(order),
            message,
        },
    )
}

/// Find the order a return URL refers to, from whichever parameter the
/// gateway used. No writes happen here.
async fn find_order(params: &ReturnQuery) -> laravel::Result<Option<Order>> {
    if let Some(data) = params.data.as_deref() {
        let Ok(number) = payments::returns::esewa_transaction_uuid(data) else {
            return Ok(None);
        };

        return Order::query().filter(Order::number.eq(number.as_str())).first().await;
    }

    if let Some(pidx) = params.pidx.as_deref() {
        return Order::query().filter(Order::gateway_ref.eq(pidx)).first().await;
    }

    let Some(number) = params.order.as_deref() else {
        return Ok(None);
    };

    Order::query().filter(Order::number.eq(number)).first().await
}

/// The eSewa/Khalti success URL. It verifies server-to-server before changing
/// anything; a reloaded URL lands here again and is a no-op once paid.
pub async fn success(Query(params): Query<ReturnQuery>) -> laravel::Result<Page> {
    let Some(order) = find_order(&params).await? else {
        return Ok(return_page(
            "failure",
            None,
            Some("We could not find this order.".to_string()),
        ));
    };

    if matches!(order.status, OrderStatus::Paid | OrderStatus::Fulfilled) {
        return Ok(return_page("success", Some(order), None));
    }

    // Cash is collected at the door; nothing to confirm with a gateway.
    if order.payment_method == PaymentKind::Cod {
        return Ok(return_page("success", Some(order), None));
    }

    let verification = payments::verify::verify(
        &order,
        &ReturnParams {
            data: params.data.clone(),
            pidx: params.pidx.clone(),
            status: params.status.clone(),
        },
    )
    .await?;

    match verification {
        Verification::Paid { transaction_id } => match payments::paid::mark_paid(order.id, transaction_id).await {
            Ok(paid) => Ok(return_page("success", Some(paid.order), None)),
            Err(error) => {
                tracing::error!(
                    order = %order.number,
                    %error,
                    "verified payment could not be applied"
                );

                Ok(return_page(
                    "failure",
                    Some(order),
                    Some(
                        "The payment was confirmed, but the order could not be updated. Please contact us.".to_string(),
                    ),
                ))
            }
        },
        Verification::NotPaid { reason } => Ok(return_page("failure", Some(order), Some(reason))),
        Verification::AmountMismatch { .. } => Ok(return_page(
            "mismatch",
            Some(order),
            Some(
                "The amount reported by the gateway does not match this order. Nothing was changed; please contact us."
                    .to_string(),
            ),
        )),
        Verification::Invalid { reason } => Ok(return_page("failure", Some(order), Some(reason))),
    }
}

/// The failure URL never marks anything. It only tells the customer the payment
/// did not complete and leaves the order pending for a retry.
pub async fn failure(Query(params): Query<ReturnQuery>) -> laravel::Result<Page> {
    let order = find_order(&params).await?;

    Ok(return_page(
        "failure",
        order,
        Some("The payment was cancelled or did not complete. Nothing was charged.".to_string()),
    ))
}
