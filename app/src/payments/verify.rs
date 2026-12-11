//! Server-to-server confirmation.
//!
//! A return URL is a signal, not proof. eSewa's callback is decoded and its
//! signature checked, then the status API is asked; Khalti's callback only
//! supplies a `pidx` which the lookup API must confirm. Both must report the
//! exact amount stored on the order.

use serde::Deserialize;
use serde_json::json;

use super::returns::{decode_esewa, paisa_from_rupees, verify_esewa_signature};
use super::rupees;
use crate::config::payments::Payments;
use crate::models::{Order, PaymentKind};

/// What a return request carried, before it is attributed to an order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReturnParams {
    /// eSewa's Base64 result bundle.
    pub data: Option<String>,
    /// Khalti's payment id.
    pub pidx: Option<String>,
    /// Khalti's callback status. Routing only; never proof.
    pub status: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verification {
    Paid { transaction_id: Option<String> },
    NotPaid { reason: String },
    AmountMismatch { expected_paisa: i64, reported_paisa: i64 },
    Invalid { reason: String },
}

#[derive(Debug, Deserialize)]
struct EsewaStatus {
    status: Option<String>,
    total_amount: Option<String>,
    transaction_code: Option<String>,
}

/// Confirm the gateway says this order was paid.
pub async fn verify(order: &Order, params: &ReturnParams) -> laravel::Result<Verification> {
    match order.payment_method {
        PaymentKind::Esewa => verify_esewa(order, params).await,
        PaymentKind::Khalti => verify_khalti(order, params).await,
        PaymentKind::Cod => Ok(Verification::NotPaid {
            reason: "Cash on delivery is collected at the door; nothing to verify.".to_string(),
        }),
    }
}

async fn verify_esewa(order: &Order, params: &ReturnParams) -> laravel::Result<Verification> {
    let Some(data) = params.data.as_deref() else {
        return Ok(Verification::Invalid {
            reason: "eSewa returned no payment data.".to_string(),
        });
    };

    let callback = match decode_esewa(data) {
        Ok(callback) => callback,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "eSewa callback could not be decoded");
            return Ok(Verification::Invalid {
                reason: "The eSewa response could not be read.".to_string(),
            });
        }
    };

    let config = laravel::config();
    let payments = config.section::<Payments>();

    if callback.product_code != payments.esewa_product_code {
        return Ok(Verification::Invalid {
            reason: "The payment was made for a different merchant.".to_string(),
        });
    }

    if callback.transaction_uuid != order.number {
        return Ok(Verification::Invalid {
            reason: "The payment does not match this order.".to_string(),
        });
    }

    if !verify_esewa_signature(&callback, &payments.esewa_secret_key.as_deref().unwrap_or_default()) {
        tracing::warn!(order = %order.number, "eSewa callback signature did not verify");
        return Ok(Verification::Invalid {
            reason: "The eSewa response signature did not verify.".to_string(),
        });
    }

    let expected = rupees(order.total_paisa);
    let response = laravel::http::client::get(format!("{}/api/epay/transaction/status/", payments.esewa_base_url))
        .query(json!({
            "product_code": payments.esewa_product_code,
            "total_amount": expected,
            "transaction_uuid": order.number,
        }))
        .await;

    let response = match response {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "eSewa status API unreachable");
            return Ok(Verification::NotPaid {
                reason: "The payment provider could not be reached; the order is still pending.".to_string(),
            });
        }
    };

    let response = match response.ensure_successful() {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "eSewa status API refused the request");
            return Ok(Verification::NotPaid {
                reason: "The payment provider could not confirm the payment; the order is still pending.".to_string(),
            });
        }
    };

    let status: EsewaStatus = match response.json() {
        Ok(status) => status,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "eSewa status API returned an unreadable body");
            return Ok(Verification::NotPaid {
                reason: "The payment provider's answer could not be read; the order is still pending.".to_string(),
            });
        }
    };

    if status.status.as_deref() != Some("COMPLETE") {
        return Ok(Verification::NotPaid {
            reason: "eSewa has not completed this payment.".to_string(),
        });
    }

    let Some(reported_paisa) = status.total_amount.as_deref().and_then(paisa_from_rupees) else {
        return Ok(Verification::Invalid {
            reason: "eSewa reported an unreadable amount.".to_string(),
        });
    };

    if reported_paisa != order.total_paisa {
        tracing::error!(
            order = %order.number,
            expected_paisa = order.total_paisa,
            reported_paisa,
            "eSewa amount mismatch"
        );
        return Ok(Verification::AmountMismatch {
            expected_paisa: order.total_paisa,
            reported_paisa,
        });
    }

    Ok(Verification::Paid {
        transaction_id: status.transaction_code,
    })
}

async fn verify_khalti(order: &Order, params: &ReturnParams) -> laravel::Result<Verification> {
    let Some(pidx) = params.pidx.as_deref() else {
        return Ok(Verification::Invalid {
            reason: "Khalti returned no payment id.".to_string(),
        });
    };

    if order.gateway_ref.as_deref() != Some(pidx) {
        return Ok(Verification::Invalid {
            reason: "The payment does not match this order.".to_string(),
        });
    }

    let config = laravel::config();
    let payments = config.section::<Payments>();
    let secret = payments.khalti_secret_key.as_deref().unwrap_or_default();

    if secret.is_empty() {
        return Ok(Verification::Invalid {
            reason: "Khalti is not configured.".to_string(),
        });
    }

    let response = laravel::http::client::post(format!("{}/api/v2/epayment/lookup/", payments.khalti_base_url))
        .header("Authorization", format!("Key {secret}"))
        .json(json!({ "pidx": pidx }))
        .await;

    let response = match response {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "Khalti lookup API unreachable");
            return Ok(Verification::NotPaid {
                reason: "The payment provider could not be reached; the order is still pending.".to_string(),
            });
        }
    };

    let response = match response.ensure_successful() {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "Khalti lookup API refused the request");
            return Ok(Verification::NotPaid {
                reason: "The payment provider could not confirm the payment; the order is still pending.".to_string(),
            });
        }
    };

    let body: serde_json::Value = match response.json() {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(%error, order = %order.number, "Khalti lookup returned an unreadable body");
            return Ok(Verification::NotPaid {
                reason: "The payment provider's answer could not be read; the order is still pending.".to_string(),
            });
        }
    };

    if body.get("status").and_then(|status| status.as_str()) != Some("Completed") {
        return Ok(Verification::NotPaid {
            reason: "Khalti has not completed this payment.".to_string(),
        });
    }

    let reported_paisa = body.get("total_amount").and_then(|amount| {
        amount
            .as_i64()
            .or_else(|| amount.as_str().and_then(|value| value.parse().ok()))
    });

    let Some(reported_paisa) = reported_paisa else {
        return Ok(Verification::Invalid {
            reason: "Khalti reported an unreadable amount.".to_string(),
        });
    };

    if reported_paisa != order.total_paisa {
        tracing::error!(
            order = %order.number,
            expected_paisa = order.total_paisa,
            reported_paisa,
            "Khalti amount mismatch"
        );
        return Ok(Verification::AmountMismatch {
            expected_paisa: order.total_paisa,
            reported_paisa,
        });
    }

    Ok(Verification::Paid {
        transaction_id: body
            .get("transaction_id")
            .and_then(|id| id.as_str())
            .map(str::to_string),
    })
}
