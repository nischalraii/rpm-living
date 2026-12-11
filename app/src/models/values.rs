//! Column values shared by more than one model.
//!
//! Each enum is stored as its Serde name in a text column, so the database
//! holds the same strings the storefront and checkout exchange.

use laravel::Enum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Helmets,
    Gear,
    Parts,
    Accessories,
    Maintenance,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Helmets => "helmets",
            Self::Gear => "gear",
            Self::Parts => "parts",
            Self::Accessories => "accessories",
            Self::Maintenance => "maintenance",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "helmets" => Some(Self::Helmets),
            "gear" => Some(Self::Gear),
            "parts" => Some(Self::Parts),
            "accessories" => Some(Self::Accessories),
            "maintenance" => Some(Self::Maintenance),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum Size {
    S,
    M,
    L,
    XL,
}

impl std::fmt::Display for Size {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::XL => "XL",
        };

        formatter.write_str(label)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryMethod {
    Standard,
    Express,
}

impl DeliveryMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Express => "express",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentKind {
    Cod,
    Esewa,
    Khalti,
}

impl PaymentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cod => "cod",
            Self::Esewa => "esewa",
            Self::Khalti => "khalti",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cod => "Cash on Delivery (COD)",
            Self::Esewa => "eSewa Digital Wallet",
            Self::Khalti => "Khalti Payment Gateway",
        }
    }
}

/// What a saved payment method is. Card rows hold a label and masked digits,
/// never a card number, and card payment is not offered at checkout in v1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethodKind {
    Esewa,
    Khalti,
    Card,
}

impl PaymentMethodKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Esewa => "esewa",
            Self::Khalti => "khalti",
            Self::Card => "card",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Esewa => "eSewa Wallet",
            Self::Khalti => "Khalti Wallet",
            Self::Card => "Bank Card",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    AwaitingPayment,
    Paid,
    Fulfilled,
    Cancelled,
}

/// Who a CMS navigation item renders for. `all` is both principals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NavAudience {
    All,
    Guests,
    Members,
}

impl NavAudience {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Guests => "guests",
            Self::Members => "members",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "all" => Some(Self::All),
            "guests" => Some(Self::Guests),
            "members" => Some(Self::Members),
            _ => None,
        }
    }
}

/// The shape of one homepage section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HomeSectionKind {
    ProductRow,
    CategoryRow,
    TextBlock,
}

impl HomeSectionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProductRow => "product_row",
            Self::CategoryRow => "category_row",
            Self::TextBlock => "text_block",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "product_row" => Some(Self::ProductRow),
            "category_row" => Some(Self::CategoryRow),
            "text_block" => Some(Self::TextBlock),
            _ => None,
        }
    }
}

/// Where a `product_row` section gets its tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProductSource {
    Newest,
    Category,
    Manual,
}

impl ProductSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Newest => "newest",
            Self::Category => "category",
            Self::Manual => "manual",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "newest" => Some(Self::Newest),
            "category" => Some(Self::Category),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}
