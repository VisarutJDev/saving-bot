// use sqlx::types::chrono::Utc;
use sqlx::{Pool, Postgres};

pub async fn init_db(pool: &Pool<Postgres>) -> Result<(), sqlx::Error> {
    // Create tables if they don't exist
    // users: id, line_user_id (unique), created_at
    // transactions: id, user_id (fk), amount (bigint), kind (income|outcome), note, created_at
    let create_users = r#"
    CREATE TABLE IF NOT EXISTS users (
        id BIGSERIAL PRIMARY KEY,
        line_user_id TEXT NOT NULL UNIQUE,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );
    "#;

    let create_transactions = r#"
    CREATE TABLE IF NOT EXISTS transactions (
        id BIGSERIAL PRIMARY KEY,
        user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        amount BIGINT NOT NULL,
        kind TEXT NOT NULL CHECK (kind IN ('income','outcome')),
        note TEXT,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );
    "#;

    sqlx::query(create_users).execute(pool).await?;
    sqlx::query(create_transactions).execute(pool).await?;

    Ok(())
}

pub async fn upsert_user(pool: &Pool<Postgres>, line_user_id: &str) -> Result<i64, sqlx::Error> {
    // Try to insert, if conflict do nothing, then select id
    let insert_q = r#"
    INSERT INTO users (line_user_id, created_at)
    VALUES ($1, now())
    ON CONFLICT (line_user_id) DO NOTHING;
    "#;
    sqlx::query(insert_q)
        .bind(line_user_id)
        .execute(pool)
        .await?;

    let row: (i64,) = sqlx::query_as("SELECT id FROM users WHERE line_user_id = $1")
        .bind(line_user_id)
        .fetch_one(pool)
        .await?;

    Ok(row.0)
}

pub async fn insert_transaction(
    pool: &Pool<Postgres>,
    user_id: i64,
    amount: i64,
    kind: &str,
    note: Option<&str>,
) -> Result<i64, sqlx::Error> {
    let q = r#"
    INSERT INTO transactions (user_id, amount, kind, note, created_at)
    VALUES ($1, $2, $3, $4, now())
    RETURNING id;
    "#;

    let row: (i64,) = sqlx::query_as(q)
        .bind(user_id)
        .bind(amount)
        .bind(kind)
        .bind(note)
        .fetch_one(pool)
        .await?;

    Ok(row.0)
}

pub async fn get_balance(pool: &Pool<Postgres>, user_id: i64) -> Result<i64, sqlx::Error> {
    // income adds, outcome subtracts.
    // Cast SUM to BIGINT because SUM() returns NUMERIC in PostgreSQL
    let q = r#"
    SELECT CAST(COALESCE(SUM(CASE WHEN kind = 'income' THEN amount WHEN kind = 'outcome' THEN -amount END), 0) AS BIGINT) as balance
    FROM transactions
    WHERE user_id = $1;
    "#;

    let row: (i64,) = sqlx::query_as(q).bind(user_id).fetch_one(pool).await?;
    Ok(row.0)
}
