use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The account the catalogue seeder creates. Set `ADMIN_PASSWORD` in `.env` to
/// choose one; otherwise the seeder prints a random password once.
#[derive(Debug, Clone, Section)]
pub struct StoreAdmin {
    #[env("ADMIN_EMAIL", default = "admin@rpmliving.com.np")]
    pub email: String,

    #[env("ADMIN_PASSWORD")]
    pub password: Option<String>,
}
