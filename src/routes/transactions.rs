use axum::{routing::get, routing::post, Router};

use crate::handlers::transactions_handler::{create_transaction_handler, get_balance_handler};

pub fn create_routes() -> Router {
    Router::new()
        .route(
            "/users/:line_user_id/transactions",
            post(create_transaction_handler),
        )
        .route("/users/:line_user_id/balance", get(get_balance_handler))
}
