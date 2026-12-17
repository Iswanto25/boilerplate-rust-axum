use sqlx::PgPool;

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>("SELECT email FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
}
