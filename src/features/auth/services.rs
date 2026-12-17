use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::repositories;

const TOKEN_TTL_HOURS: i64 = 24;
const MIN_PASSWORD_LEN: usize = 8;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub exp: usize,
}

pub struct AuthService;

impl AuthService {
    pub async fn login(
        pool: &PgPool,
        jwt_secret: &str,
        email: &str,
        password: &str,
    ) -> Result<String, String> {
        let user = match repositories::find_user_by_email(pool, email).await {
            Ok(Some(user)) => user,
            Ok(None) => return Err("Email atau password salah".to_string()),
            Err(e) => return Err(format!("Database error: {e}")),
        };

        let parsed_hash = PasswordHash::new(&user.password)
            .map_err(|_| "Password hash tidak valid".to_string())?;

        if Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_err()
        {
            return Err("Email atau password salah".to_string());
        }

        let exp = (Utc::now() + Duration::hours(TOKEN_TTL_HOURS)).timestamp() as usize;
        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email,
            exp,
        };

        let key = EncodingKey::from_secret(jwt_secret.as_bytes())
            .map_err(|e| format!("Gagal membuat encoding key: {e}"))?;

        encode(&Header::default(), &claims, &key).map_err(|e| format!("Gagal membuat token: {e}"))
    }

    pub async fn register(pool: &PgPool, email: &str, password: &str) -> Result<String, String> {
        if !email.contains('@') {
            return Err("Email tidak valid".to_string());
        }
        if password.len() < MIN_PASSWORD_LEN {
            return Err(format!(
                "Password minimal {MIN_PASSWORD_LEN} karakter"
            ));
        }

        let password_hash = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(|e| format!("Gagal hashing password: {e}"))?
            .to_string();

        let name = email.split('@').next().unwrap_or(email);

        match repositories::create_user(pool, name, email, &password_hash).await {
            Ok(_) => Ok(format!("Registrasi berhasil untuk {email}")),
            Err(e)
                if e.as_database_error()
                    .is_some_and(|db_err| db_err.is_unique_violation()) =>
            {
                Err("Email sudah terdaftar".to_string())
            }
            Err(e) => Err(format!("Database error: {e}")),
        }
    }
}
