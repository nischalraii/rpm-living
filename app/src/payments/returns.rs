//! Decoding and signature checks for the parameters a gateway sends back.
//!
//! Nothing here contacts a provider. A verified callback is still only a
//! signal: the status/lookup call in `verify.rs` is what decides payment.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;

/// The Base64 `data` parameter eSewa sends to `success_url`.
#[derive(Clone, Debug, Deserialize)]
pub struct EsewaCallback {
    pub status: String,
    pub total_amount: String,
    pub transaction_uuid: String,
    pub transaction_code: Option<String>,
    pub product_code: String,
    pub signed_field_names: String,
    pub signature: String,
}

impl EsewaCallback {
    fn field(&self, name: &str) -> Option<&str> {
        match name {
            "total_amount" => Some(self.total_amount.as_str()),
            "transaction_uuid" => Some(self.transaction_uuid.as_str()),
            "transaction_code" => self.transaction_code.as_deref(),
            "product_code" => Some(self.product_code.as_str()),
            "status" => Some(self.status.as_str()),
            _ => None,
        }
    }
}

/// Base64-decode and parse the callback's `data` parameter.
pub fn decode_esewa(data: &str) -> laravel::Result<EsewaCallback> {
    let bytes = BASE64
        .decode(data.as_bytes())
        .map_err(|error| laravel::Error::msg(format!("eSewa data is not Base64: {error}")))?;

    serde_json::from_slice(&bytes)
        .map_err(|error| laravel::Error::msg(format!("eSewa data is not valid JSON: {error}")))
}

/// The `transaction_uuid` inside a callback, for finding the order.
pub fn esewa_transaction_uuid(data: &str) -> laravel::Result<String> {
    Ok(decode_esewa(data)?.transaction_uuid)
}

/// Verify the callback's own signature over its `signed_field_names`.
///
/// The signed string is `field=value` pairs joined by commas, in the order
/// `signed_field_names` gives, HMAC-SHA256 with the merchant secret, Base64.
pub fn verify_esewa_signature(callback: &EsewaCallback, secret: &str) -> bool {
    if secret.is_empty() {
        return false;
    }

    let mut message = String::new();

    for name in callback.signed_field_names.split(',') {
        let name = name.trim();
        let Some(value) = callback.field(name) else {
            return false;
        };

        if !message.is_empty() {
            message.push(',');
        }
        message.push_str(name);
        message.push('=');
        message.push_str(value);
    }

    if message.is_empty() {
        return false;
    }

    let Ok(provided) = BASE64.decode(callback.signature.as_bytes()) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };

    mac.update(message.as_bytes());
    mac.verify_slice(&provided).is_ok()
}

/// eSewa's rupee string to paisa: `"61000.00"` → `6_100_000`.
pub fn paisa_from_rupees(value: &str) -> Option<i64> {
    let value = value.trim().replace(',', "");
    let (whole, fraction) = match value.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (value.as_str(), ""),
    };

    let whole: i64 = whole.parse().ok()?;
    let fraction: i64 = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().ok()? * 10,
        _ => fraction.get(..2)?.parse().ok()?,
    };

    Some(whole * 100 + fraction)
}
