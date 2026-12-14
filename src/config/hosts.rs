use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Hosts {
    /// Hosts to answer besides `APP_URL`'s, like a LAN name or address.
    #[env("TRUSTED_HOSTS", separator = ",")]
    pub trusted: Vec<String>,
}
