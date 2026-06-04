use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PaymentAttempt {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub status: String,
    pub psp_reference: Option<String>,
    pub failure_code: Option<String>,
    pub idempotency_key: String,
    pub created_at: NaiveDateTime,
}