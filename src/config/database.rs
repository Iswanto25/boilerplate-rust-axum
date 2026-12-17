use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn connect_db(database_url: &str) -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Gagal terhubung ke database PostgreSQL");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Gagal menjalankan migrasi database");

    let db = pool.connect_options();
    tracing::info!(
        host = db.get_host(),
        port = db.get_port(),
        database = db.get_database().unwrap_or("(default)"),
        pool_size = pool.size(),
        "Connected to database, migrations up to date"
    );

    pool
}
