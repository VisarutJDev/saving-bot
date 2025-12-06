#[derive(Debug, serde::Deserialize)]
pub struct LineWebhookRequest {
    #[serde(rename = "destination")]
    pub destination: Option<String>,
    pub events: Vec<WebhookEvent>,
}

#[derive(Debug, serde::Deserialize)]
pub struct WebhookEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub message: Option<Message>,
    #[serde(rename = "webhookEventId")]
    pub webhook_event_id: String,
    #[serde(rename = "deliveryContext")]
    pub delivery_context: Option<DeliveryContext>,
    pub timestamp: i64,
    pub source: Option<EventSource>,
    #[serde(rename = "replyToken")]
    pub reply_token: Option<String>,
    pub mode: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct Message {
    pub id: String,
    #[serde(rename = "type")]
    pub message_type: String,
    pub text: Option<String>,
    #[serde(rename = "quoteToken")]
    pub quote_token: Option<String>,
    #[serde(rename = "markAsReadToken")]
    pub mark_as_read_token: Option<String>,
}

// #[derive(Debug, serde::Deserialize)]
#[derive(Debug, serde::Deserialize)]
pub struct EventSource {
    #[serde(rename = "type")]
    pub source_type: Option<String>,
    #[serde(rename = "userId")]
    pub user_id: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct DeliveryContext {
    #[serde(rename = "isRedelivery")]
    pub is_redelivery: bool,
}
