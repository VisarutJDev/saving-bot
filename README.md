# saving-bot

This service accepts LINE webhook events, replies to users, and stores user & transaction data in PostgreSQL. It also forwards events to n8n.

Environment variables (use a `.env` file or set in your environment):

- `DATABASE_URL` - Postgres connection string, e.g. `postgres://user:pass@localhost:5432/saving_bot`
- `LINE_CHANNEL_ACCESS_TOKEN` - LINE Messaging API channel access token
- `N8N_WEBHOOK_URL` - URL to forward events to n8n (optional)

Quick start:

1. Create database and run the SQL in `sql/init.sql` (or let the app create tables at startup).

2. Start the server:

```bash
export DATABASE_URL='postgres://postgres:postgres@localhost:5432/saving_bot'
export LINE_CHANNEL_ACCESS_TOKEN='your_token'
export N8N_WEBHOOK_URL='http://localhost:5678/webhook/your-endpoint'
cargo run
```

API endpoints added:

- POST /users/:line_user_id/transactions  — add a transaction (JSON body: amount, kind (income|outcome), note)
- GET /users/:line_user_id/balance — get balance in cents
# saving-bot
RUST connect with LINE API and forward to n8n to process request

# Feaure
1. Receive request and saving to DB by transactions
2. Show as web UI on Line LiFF or what ever as summary and transaction by transactions
3. Export as excel sheet