use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    // `DATABASE_URL`, when set, still replaces this URL through `apply_env`.
    database
        .add_connection("postgres", ConnectionConfig::new(postgres_url(env)))
        .apply_env(env);

    database
}

/// Builds the connection URL from the `DB_*` variables.
fn postgres_url(env: &Env) -> String {
    let host: String = env.get("DB_HOST").unwrap_or_else(|| "127.0.0.1".into());
    let port: u16 = env.get("DB_PORT").unwrap_or(5432);
    let database: String = env.get("DB_DATABASE").unwrap_or_else(|| "laravel".into());
    let username: String = env.get("DB_USERNAME").unwrap_or_else(|| "postgres".into());
    let password: String = env.get("DB_PASSWORD").unwrap_or_default();

    let credentials = credentials(&username, &password);

    format!("postgres://{credentials}@{host}:{port}/{database}")
}

/// Escapes both parts, so a password may contain characters like `@`, `:` or `/`.
fn credentials(username: &str, password: &str) -> String {
    let username = utf8_percent_encode(username, NON_ALPHANUMERIC);

    if password.is_empty() {
        return username.to_string();
    }

    format!("{username}:{}", utf8_percent_encode(password, NON_ALPHANUMERIC))
}
