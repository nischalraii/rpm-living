//! The payment boundary.
//!
//! Checkout asks a `PaymentGateway` to start a payment and nothing more.
//! Whether an order is actually paid is decided by verification (stage 06),
//! never by a redirect parameter.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, OnceLock};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use hmac::{Hmac, Mac};
use sha2::Sha256;

pub mod paid;
pub mod returns;
pub mod verify;

use crate::config::payments::Payments;
use crate::models::{Order, PaymentKind};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// What the browser should do after an order is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaymentInitiation {
    /// Nothing to do: cash is collected at the door.
    Cod,
    /// Send the browser to a provider-hosted payment page.
    /// `reference` is the provider's id for this payment (Khalti's `pidx`), when
    /// it is known at initiation.
    Redirect { url: String, reference: Option<String> },
    /// Render and auto-submit a signed form.
    Form {
        action: String,
        fields: Vec<(String, String)>,
    },
}

#[derive(Clone, Debug)]
pub struct ReturnUrls {
    pub success: String,
    pub failure: String,
}

pub trait PaymentGateway: Send + Sync {
    fn initiate<'a>(&'a self, order: &'a Order, returns: &'a ReturnUrls) -> BoxFuture<'a, PaymentInitiation>;
}

/// The gateway for a method. Cash on delivery never leaves the app; the two
/// wallets use the fake until `PAYMENTS_FAKE=false` and their keys exist.
pub fn gateway_for(kind: PaymentKind) -> Box<dyn PaymentGateway> {
    let config = laravel::config();
    let payments = config.section::<Payments>();

    match kind {
        PaymentKind::Cod => Box::new(CodGateway),
        _ if payments.fake => Box::new(FakeGateway),
        PaymentKind::Esewa => Box::new(EsewaGateway::from(payments)),
        PaymentKind::Khalti => Box::new(KhaltiGateway::from(payments)),
    }
}

pub struct CodGateway;

impl PaymentGateway for CodGateway {
    fn initiate<'a>(&'a self, _order: &'a Order, _returns: &'a ReturnUrls) -> BoxFuture<'a, PaymentInitiation> {
        Box::pin(async { Ok(PaymentInitiation::Cod) })
    }
}

/// A charge the fake was asked to start, so tests can assert what was sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeCharge {
    pub order_number: String,
    pub amount_paisa: i64,
    pub method: PaymentKind,
    pub success_url: String,
    pub failure_url: String,
}

static CHARGES: OnceLock<Mutex<Vec<FakeCharge>>> = OnceLock::new();

fn charges() -> &'static Mutex<Vec<FakeCharge>> {
    CHARGES.get_or_init(|| Mutex::new(Vec::new()))
}

/// Every charge the fake has started in this process, oldest first.
pub fn fake_charges() -> Vec<FakeCharge> {
    charges().lock().map(|charges| charges.clone()).unwrap_or_default()
}

pub struct FakeGateway;

impl PaymentGateway for FakeGateway {
    fn initiate<'a>(&'a self, order: &'a Order, returns: &'a ReturnUrls) -> BoxFuture<'a, PaymentInitiation> {
        let success = returns.success.clone();
        let order_number = order.number.clone();
        let amount_paisa = order.total_paisa;
        let method = order.payment_method;
        let failure_url = returns.failure.clone();

        Box::pin(async move {
            if let Ok(mut charges) = charges().lock() {
                charges.push(FakeCharge {
                    order_number: order_number.clone(),
                    amount_paisa,
                    method,
                    success_url: success.clone(),
                    failure_url,
                });
            }

            Ok(PaymentInitiation::Redirect {
                url: format!("{success}?order={order_number}&fake=1"),
                reference: Some(format!("fake-{order_number}")),
            })
        })
    }
}

pub struct EsewaGateway {
    product_code: String,
    secret: String,
    base_url: String,
}

impl From<&Payments> for EsewaGateway {
    fn from(payments: &Payments) -> Self {
        Self {
            product_code: payments.esewa_product_code.clone(),
            secret: payments.esewa_secret_key.clone().unwrap_or_default(),
            base_url: payments.esewa_base_url.clone(),
        }
    }
}

impl PaymentGateway for EsewaGateway {
    fn initiate<'a>(&'a self, order: &'a Order, returns: &'a ReturnUrls) -> BoxFuture<'a, PaymentInitiation> {
        Box::pin(async move {
            if self.secret.is_empty() {
                return Err(laravel::Error::msg(
                    "ESEWA_SECRET_KEY is not configured; cannot start an eSewa payment",
                ));
            }

            // eSewa takes rupees with two decimals.
            let total = rupees(order.total_paisa);
            let uuid = &order.number;
            let signature = esewa_signature(&total, uuid, &self.product_code, &self.secret);

            let fields = vec![
                ("amount".to_string(), total.clone()),
                ("tax_amount".to_string(), "0".to_string()),
                ("product_service_charge".to_string(), "0".to_string()),
                ("product_delivery_charge".to_string(), "0".to_string()),
                ("total_amount".to_string(), total),
                ("transaction_uuid".to_string(), uuid.to_string()),
                ("product_code".to_string(), self.product_code.clone()),
                ("success_url".to_string(), returns.success.clone()),
                ("failure_url".to_string(), returns.failure.clone()),
                (
                    "signed_field_names".to_string(),
                    "total_amount,transaction_uuid,product_code".to_string(),
                ),
                ("signature".to_string(), signature),
            ];

            Ok(PaymentInitiation::Form {
                action: format!("{}/api/epay/main/v2/form", self.base_url),
                fields,
            })
        })
    }
}

/// `base64(HMAC-SHA256(secret, "total_amount=…,transaction_uuid=…,product_code=…"))`
pub fn esewa_signature(total: &str, uuid: &str, product_code: &str, secret: &str) -> String {
    let message = format!("total_amount={total},transaction_uuid={uuid},product_code={product_code}");

    // HMAC-SHA256 accepts keys of any length; the fallback is unreachable in
    // practice and yields an empty signature that verification will reject.
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(message.as_bytes());

    BASE64.encode(mac.finalize().into_bytes())
}

/// Paisa to eSewa's rupee string: 4_850_000 → "48500.00".
pub fn rupees(paisa: i64) -> String {
    format!("{}.{:02}", paisa / 100, paisa.rem_euclid(100))
}

pub struct KhaltiGateway {
    secret: String,
    base_url: String,
    website_url: String,
}

impl From<&Payments> for KhaltiGateway {
    fn from(payments: &Payments) -> Self {
        let website_url = laravel::config().app.url.clone();

        Self {
            secret: payments.khalti_secret_key.clone().unwrap_or_default(),
            base_url: payments.khalti_base_url.clone(),
            website_url,
        }
    }
}

impl PaymentGateway for KhaltiGateway {
    fn initiate<'a>(&'a self, order: &'a Order, returns: &'a ReturnUrls) -> BoxFuture<'a, PaymentInitiation> {
        Box::pin(async move {
            if self.secret.is_empty() {
                return Err(laravel::Error::msg(
                    "KHALTI_SECRET_KEY is not configured; cannot start a Khalti payment",
                ));
            }

            let body = serde_json::json!({
                "return_url": returns.success,
                "website_url": self.website_url,
                "amount": order.total_paisa,
                "purchase_order_id": order.number,
                "purchase_order_name": format!("RPM LIVING order {}", order.number),
                "customer_info": {
                    "name": order.name,
                    "email": order.email,
                    "phone": order.phone,
                },
            });

            let response: serde_json::Value =
                laravel::http::client::post(format!("{}/api/v2/epayment/initiate/", self.base_url))
                    .header("Authorization", format!("Key {}", self.secret))
                    .json(body)
                    .await?
                    .json()?;

            let payment_url = response
                .get("payment_url")
                .and_then(|url| url.as_str())
                .ok_or_else(|| laravel::Error::msg("Khalti returned no payment_url"))?;
            let pidx = response.get("pidx").and_then(|pidx| pidx.as_str());

            Ok(PaymentInitiation::Redirect {
                url: payment_url.to_string(),
                reference: pidx.map(str::to_string),
            })
        })
    }
}
