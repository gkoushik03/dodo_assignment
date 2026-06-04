use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use reqwest::Client;
use sha2::{Digest, Sha256};
use tokio::time::{timeout, Duration};

use crate::{
    auth::api_key::AuthBusiness,
    db::AppState,
};
#[derive(Deserialize)]
pub struct PayInvoiceRequest {
    pub card_token: String,
}

#[derive(Serialize, Deserialize)]
pub struct PSPResponse {
    pub status: String,
    pub psp_ref: Option<String>,
    pub code: Option<String>,
}
pub async fn pay_invoice(
    State(state): State<AppState>,
    auth: AuthBusiness,
    Path(invoice_id): Path<Uuid>,
    headers: HeaderMap,
    Json(payload): Json<PayInvoiceRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)>{
    let idempotency_key = headers
        .get("Idempotency-Key")
        .ok_or((StatusCode::BAD_REQUEST, "Missing Idempotency-Key".to_string()))?
        .to_str()
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid Idempotency-Key".to_string()))?;
        let request_hash = {
        let mut hasher = Sha256::new();
        hasher.update(invoice_id.to_string());
        hasher.update(&payload.card_token);
        format!("{:x}", hasher.finalize())
    };
        let existing = sqlx::query!(
        r#"
        SELECT request_hash, response_body, status_code
        FROM idempotency_keys
        WHERE key = $1
        "#,
        idempotency_key
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if let Some(record) = existing {
        if record.request_hash != request_hash {
            return Err((StatusCode::CONFLICT, "Idempotency key reused with different request".to_string()));
        }

        if let Some(body) = record.response_body {
            return Ok(Json(body));
        }
    }
let mut tx = state.db.begin().await.map_err(|e| (
    StatusCode::INTERNAL_SERVER_ERROR,
    e.to_string()
))?;
let invoice = sqlx::query!(
    r#"
    SELECT id, state
    FROM invoices
    WHERE id = $1 AND business_id = $2
    FOR UPDATE
    "#,
    invoice_id,
    auth.business_id
)
.fetch_optional(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

let invoice = invoice.ok_or((StatusCode::NOT_FOUND, "Invoice not found".to_string()))?;

if invoice.state != "OPEN" {
    return Err((StatusCode::BAD_REQUEST, format!("Invoice already in state {}", invoice.state)));
}
let existing = sqlx::query!(
    r#"
    SELECT id, status
    FROM payment_attempts
    WHERE invoice_id = $1 AND idempotency_key = $2
    "#,
    invoice_id,
    idempotency_key
)
.fetch_optional(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
if let Some(attempt) = existing {
    return Ok(Json(serde_json::json!({
        "payment_attempt_id": attempt.id,
        "status": attempt.status
    })));
}

let payment_attempt_id = Uuid::new_v4();
sqlx::query!(
    r#"
    INSERT INTO payment_attempts
    (id, invoice_id, status, idempotency_key)
    VALUES ($1, $2, 'PENDING', $3)
    ON CONFLICT (invoice_id, idempotency_key)
    DO NOTHING
    "#,
    payment_attempt_id,
    invoice_id,
    idempotency_key
)
.execute(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
let client = Client::new();

let psp_result = timeout(
    Duration::from_secs(3),
    client
        .post("http://mock-psp:3000/mock-psp/pay")
        .json(&serde_json::json!({
            "card_token": payload.card_token
        }))
        .send()
).await;

let psp_response = match psp_result {
    Ok(Ok(resp)) => resp,
    Ok(Err(e)) => return Err((StatusCode::BAD_GATEWAY, e.to_string())),
    Err(_) => return Err((StatusCode::GATEWAY_TIMEOUT, "PSP timeout".to_string())),
};

let psp: PSPResponse = match psp_response.json().await {
    Ok(v) => v,
    Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string())),
};
if psp.status == "succeeded" {

    sqlx::query!(
        r#"
        UPDATE payment_attempts
        SET status = 'SUCCEEDED',
            psp_reference = $1
        WHERE id = $2
        "#,
        psp.psp_ref,
        payment_attempt_id
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    sqlx::query!(
        r#"
        UPDATE invoices
        SET state = 'PAID'
        WHERE id = $1
        "#,
        invoice_id
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    sqlx::query!(
        r#"
        INSERT INTO webhook_events
        (id, business_id, event_type, payload, status)
        VALUES ($1, $2, $3, $4, 'PENDING')
        "#,
        Uuid::new_v4(),
        auth.business_id,
        "invoice.paid",
        serde_json::json!({
            "invoice_id": invoice_id,
            "payment_attempt_id": payment_attempt_id
        })
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = serde_json::json!({
        "status": "SUCCEEDED",
        "invoice_id": invoice_id,
        "payment_attempt_id": payment_attempt_id
    });

    sqlx::query!(
        r#"
        INSERT INTO idempotency_keys
        (id, key, request_hash, response_body, status_code)
        VALUES ($1, $2, $3, $4, $5)
        "#,
        Uuid::new_v4(),
        idempotency_key,
        request_hash,
        response,
        200
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    return Ok(Json(response));
}
sqlx::query!(
    r#"
    UPDATE payment_attempts
    SET status = 'FAILED',
        failure_code = $1
    WHERE id = $2
    "#,
    psp.code,
    payment_attempt_id
)
.execute(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

sqlx::query!(
    r#"
    INSERT INTO webhook_events
    (id, business_id, event_type, payload, status)
    VALUES ($1, $2, $3, $4, 'PENDING')
    "#,
    Uuid::new_v4(),
    auth.business_id,
    "invoice.payment_failed",
    serde_json::json!({
        "invoice_id": invoice_id,
        "payment_attempt_id": payment_attempt_id
    })
)
.execute(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

let response = serde_json::json!({
    "status": "FAILED",
    "payment_attempt_id": payment_attempt_id
});

sqlx::query!(
    r#"
    INSERT INTO idempotency_keys
    (id, key, request_hash, response_body, status_code)
    VALUES ($1, $2, $3, $4, $5)
    "#,
    Uuid::new_v4(),
    idempotency_key,
    request_hash,
    response,
    400
)
.execute(&mut *tx)
.await
.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

tx.commit().await.map_err(|e| (
    StatusCode::INTERNAL_SERVER_ERROR,
    e.to_string()
))?;

Ok(Json(response))
}