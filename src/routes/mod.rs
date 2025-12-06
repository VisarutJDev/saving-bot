use axum::{routing::post, Router};

mod health;
mod transactions;

pub fn create_routes() -> Router {
    Router::new()
        .merge(health::create_routes())
        .merge(transactions::create_routes())
        .route(
            "/webhook",
            post(crate::handlers::webhook_handler::handle_webhook),
        )
}
