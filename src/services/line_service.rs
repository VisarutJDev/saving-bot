use reqwest::Client;
use serde_json::json;
use sqlx::PgPool;

const LINE_API_URL: &str = "https://api.line.me/v2/bot/message/reply";

pub async fn process_message(
    text: String,
    reply_token: Option<String>,
    pool: Option<PgPool>,
    line_user_id: Option<String>,
) {
    // Parse transaction data from text (e.g., "income 1050" or "expense 500")
    let (amount, kind, note) = parse_transaction_from_text(&text);

    // Step 1: Upsert user if error end process else continue to next step
    let user_id = match (&pool, &line_user_id) {
        (Some(db_pool), Some(user_id_str)) => {
            match crate::db::upsert_user(db_pool, user_id_str).await {
                Ok(uid) => Some(uid),
                Err(e) => {
                    eprintln!("Failed to upsert user: {}", e);
                    return; // End process on error
                }
            }
        }
        _ => None,
    };

    // Step 2: Insert transaction to db, if failed end process else continue to next step
    if let Some(uid) = user_id {
        if let Some(db_pool) = pool.as_ref() {
            match crate::db::insert_transaction(db_pool, uid, amount, &kind, note.as_deref()).await
            {
                Ok(_tx_id) => {
                    println!("Transaction inserted successfully for user {}", uid);
                }
                Err(e) => {
                    eprintln!("Failed to insert transaction: {}", e);
                    return; // End process on error
                }
            }
        }
    }

    // Step 3: Send reply message (use token from global config)
    if let Some(reply_tok) = reply_token {
        let cfg = &crate::config::CONFIG;
        let opt_token = cfg.channel_access_token.clone();
        let response = create_response_message(&amount, &note);
        send_reply(reply_tok, response, opt_token).await;
    }
}

async fn send_reply(reply_token: String, message: serde_json::Value, channel_access_token: String) {
    let client = Client::new();

    let payload = json!({
        "replyToken": reply_token,
        "messages": [message]
    });
    // Send the request and handle both network errors and non-2xx responses.
    match client
        .post(LINE_API_URL)
        .header("Authorization", format!("Bearer {}", channel_access_token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status();
            if status.is_success() {
                // Successful reply
                println!("LINE reply sent successfully (status: {})", status);
            } else {
                // Non-success status: try to read the response body for diagnostics
                match resp.text().await {
                    Ok(body) => eprintln!(
                        "Failed to send LINE reply (status: {}). Response body: {}",
                        status, body
                    ),
                    Err(e) => eprintln!(
                        "Failed to send LINE reply (status: {}). Also failed to read body: {}",
                        status, e
                    ),
                }
            }
        }
        Err(err) => {
            // Network / request building error
            eprintln!("Error sending LINE reply: {}", err);
        }
    }
}

fn create_response_message(amount: &i64, note: &Option<String>) -> serde_json::Value {
    use crate::models::line_messages;

    // Obtain the template JSON value
    let mut original_string = line_messages::get_success_message().to_string();

    // Prepare replacement strings
    let name_repl = note.clone().unwrap_or_else(|| "-".to_string());
    original_string = original_string.replace("{{transaction_name}}", &name_repl);

    let money_repl = format!("{}", amount);
    original_string = original_string.replace("{{money_amount}}", &money_repl);
    serde_json::from_str(&original_string).unwrap()
}

fn parse_transaction_from_text(text: &str) -> (i64, String, Option<String>) {
    // Simple parser for transaction format: "income 1050 salary" or "expense 500"
    // Returns (amount, kind, note)
    let parts: Vec<&str> = text.trim().split_whitespace().collect();

    if parts.is_empty() {
        return (0, "outcome".to_string(), None);
    }

    let kind = match parts[0].to_lowercase().as_str() {
        "เงินเข้า" | "เข้า" | "income" | "in" | "add" => {
            "income".to_string()
        }
        "เงินออก" | "ออก" | "expense" | "ex" | "out" | "outcome" => {
            "outcome".to_string()
        }
        _ => "outcome".to_string(),
    };

    let amount = if parts.len() > 1 {
        parts[1].parse::<i64>().unwrap_or(0)
    } else {
        0
    };

    let note = if parts.len() > 2 {
        Some(parts[2..].join(" "))
    } else {
        None
    };

    (amount, kind, note)
}
