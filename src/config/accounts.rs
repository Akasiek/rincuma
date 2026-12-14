use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Accounts {
    /// Whether anyone may create an account at `/register`.
    #[env("REGISTRATION_ENABLED", default = false)]
    pub registration_enabled: bool,
    /// The first admin's email, created by `admin:create` while there are no users.
    #[env("ADMIN_EMAIL")]
    pub admin_email: Option<String>,
    /// The first admin's password, created by `admin:create` while there are no users.
    #[env("ADMIN_PASSWORD")]
    pub admin_password: Option<String>,
}
