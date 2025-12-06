use crate::{models::line_webhook::LineWebhookRequest, services::line_service};
use axum::{extract::Extension, Json};
use sqlx::PgPool;

pub async fn handle_webhook(
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<LineWebhookRequest>,
) {
    // Process each event in the webhook request
    for event in payload.events {
        if let Some(message) = event.message {
            if let Some(text) = message.text {
                // If the event contains a source user id, pass it to the service
                let line_user_id = event.source.as_ref().and_then(|s| s.user_id.clone());
                // Handle the message based on its content, optionally with DB pool and user id
                line_service::process_message(
                    text,
                    event.reply_token,
                    Some(pool.clone()),
                    line_user_id,
                )
                .await;
            }
        }
    }
}
