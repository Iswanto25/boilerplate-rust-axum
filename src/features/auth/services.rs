use sqlx::PgPool;

use super::repositories;

pub struct AuthService;

impl AuthService {
    pub async fn login(pool: &PgPool, email: &str, _password: &str) -> Result<String, String> {
        match repositories::find_user_by_email(pool, email).await {
            Ok(Some(user_email)) => Ok(format!("Login berhasil untuk {user_email}")),
            Ok(None) => Err("Email atau password salah".to_string()),
            Err(e) => Err(format!("Database error: {e}")),
        }
    }

    pub async fn register(email: &str, _password: &str) -> Result<String, String> {
        // TODO: Hash password & simpan user ke database via AuthRepository
        Ok(format!("Registrasi berhasil untuk {email}"))
    }
}
