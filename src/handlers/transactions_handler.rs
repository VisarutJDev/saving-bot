use axum::{
    extract::{Extension, Json, Path},
    http::StatusCode,
};
use log::error;
use serde_json::json;
use sqlx::PgPool;

use crate::models::transaction::{BalanceResponse, TransactionRequest};

pub async fn create_transaction_handler(
    Path(line_user_id): Path<String>,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<TransactionRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    // Upsert user and then insert transaction
    match crate::db::upsert_user(&pool, &line_user_id).await {
        Ok(user_id) => {
            match crate::db::insert_transaction(
                &pool,
                user_id,
                payload.amount,
                &payload.kind,
                payload.note.as_deref(),
            )
            .await
            {
                Ok(tx_id) => (
                    StatusCode::CREATED,
                    Json(json!({"id": tx_id, "user_id": user_id})),
                ),
                Err(e) => {
                    error!("Failed to insert transaction for user {}: {}", user_id, e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({"error": format!("insert transaction error: {}", e)})),
                    )
                }
            }
        }
        Err(e) => {
            error!(
                "Failed to upsert user '{}' for transaction: {}",
                line_user_id, e
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": format!("user upsert error: {}", e)})),
            )
        }
    }
}

pub async fn get_balance_handler(
    Path(line_user_id): Path<String>,
    Extension(pool): Extension<PgPool>,
) -> (StatusCode, Json<BalanceResponse>) {
    match crate::db::upsert_user(&pool, &line_user_id).await {
        Ok(user_id) => match crate::db::get_balance(&pool, user_id).await {
            Ok(balance) => (StatusCode::OK, Json(BalanceResponse { balance })),
            Err(e) => {
                error!("Failed to get balance for user {}: {}", user_id, e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(BalanceResponse { balance: 0 }),
                )
            }
        },
        Err(e) => {
            error!(
                "Failed to upsert user '{}' for balance query: {}",
                line_user_id, e
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(BalanceResponse { balance: 0 }),
            )
        }
    }
}
