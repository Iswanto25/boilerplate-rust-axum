use std::env;
use std::str::FromStr;

#[derive(Clone, Debug)]
pub struct Env {
    pub app_host: String,
    pub app_port: u16,
    pub rust_log: String,
    pub database_url: String,
    pub jwt_secret: String,
}

impl Env {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let jwt_secret = get_env_required("JWT_SECRET");
        assert!(
            jwt_secret.len() >= 32,
            "Environment variable JWT_SECRET minimal 32 karakter"
        );

        Self {
            app_host: get_env_or("APP_HOST", "0.0.0.0"),
            app_port: get_env_parsed("APP_PORT", "8080"),
            rust_log: get_env_or("RUST_LOG", "info"),
            database_url: get_env_required("DATABASE_URL"),
            jwt_secret,
        }
    }
}

/// Mengambil nilai environment variable atau mengembalikan nilai default jika tidak ditemukan.
pub fn get_env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Mengambil nilai environment variable yang wajib ada, panic jika tidak ditemukan.
pub fn get_env_required(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| panic!("Environment variable {key} wajib diisi"))
}

/// Mengambil dan mem-parse environment variable ke tipe `T`, atau menggunakan nilai default.
pub fn get_env_parsed<T: FromStr>(key: &str, default: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    get_env_or(key, default)
        .parse::<T>()
        .unwrap_or_else(|e| panic!("Gagal mem-parse environment variable {key}: {e:?}"))
}
