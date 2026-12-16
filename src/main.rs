mod config;
#[allow(special_module_name)]
#[path = "lib/mod.rs"]
mod lib;
mod routes;

use config::database::connect_db;
use lib::env::Env;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    let env = Env::from_env();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&env.rust_log)),
        )
        .init();

    let pool = connect_db(&env.database_url).await;
    let db = pool.connect_options();
    tracing::info!(
        host = db.get_host(),
        port = db.get_port(),
        database = db.get_database().unwrap_or("(default)"),
        pool_size = pool.size(),
        "Connected to database"
    );

    let app = routes::create_router(pool);

    let addr = format!("{}:{}", env.app_host, env.app_port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    tracing::info!("Server listening on {}", addr);
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
