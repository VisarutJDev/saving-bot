use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct TransactionRequest {
    /// Amount in cents. For example, 10.50 => 1050
    pub amount: i64,
    /// Either "income" or "outcome"
    pub kind: String,
    pub note: Option<String>,
}

// #[derive(Debug, Serialize)]
// pub struct TransactionResponse {
//     pub id: i64,
//     pub user_id: i64,
//     pub amount: i64,
//     pub kind: String,
//     pub note: Option<String>,
// }

#[derive(Debug, Serialize)]
pub struct BalanceResponse {
    /// balance in cents
    pub balance: i64,
}
