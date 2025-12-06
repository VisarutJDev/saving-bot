mod config;
mod db;
mod handlers;
mod models;
mod routes;
mod services;

use axum::{Extension, Router};
use sqlx::PgPool;

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenv::dotenv().ok();

    // Load configuration
    let cfg = config::init();
    println!("Initialized configuration");
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();
    // Create DB pool
    let database_url = cfg.database_url.clone();
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to database");
    println!("Initialized database connection pool");

    // Ensure tables exist
    if let Err(e) = db::init_db(&pool).await {
        eprintln!("Failed to initialize DB schema: {}", e);
        std::process::exit(1);
    }
    println!("Initialized database schema");

    // Initialize the application router and attach DB pool as an Extension
    let app = Router::new()
        .merge(routes::create_routes())
        .layer(Extension(pool));

    // Start the server
    let addr = cfg.addr.parse().unwrap();
    let base_url = format!("http://{}", cfg.addr);
    println!("\n🚀 Server running at: {}", base_url);
    println!("\n📋 Available API endpoints:");
    println!("   GET  {}/health", base_url);
    println!("   POST {}/webhook (LINE webhook)", base_url);
    println!(
        "   POST {}/users/{{line_user_id}}/transactions (add transaction)",
        base_url
    );
    println!(
        "   GET  {}/users/{{line_user_id}}/balance (get balance)",
        base_url
    );
    println!();

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
