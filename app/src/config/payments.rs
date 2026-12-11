use laravel::config::Section;

/// Gateway settings. Until the merchant keys exist the app runs the fake
/// gateway (`PAYMENTS_FAKE=true`), which records charges and never contacts a
/// provider. Set it to `false` once both secrets are in place.
#[derive(Clone, Debug, Section)]
pub struct Payments {
    #[env("PAYMENTS_FAKE", default = true)]
    pub fake: bool,

    #[env("ESEWA_PRODUCT_CODE", default = "EPAYTEST")]
    pub esewa_product_code: String,

    #[env("ESEWA_SECRET_KEY")]
    pub esewa_secret_key: Option<String>,

    #[env("ESEWA_BASE_URL", default = "https://rc-epay.esewa.com.np")]
    pub esewa_base_url: String,

    #[env("KHALTI_SECRET_KEY")]
    pub khalti_secret_key: Option<String>,

    #[env("KHALTI_BASE_URL", default = "https://khalti.com")]
    pub khalti_base_url: String,
}
