use axum::{
    extract::State,
    Json,
};

use chrono::NaiveDateTime;
use serde::Deserialize;
use uuid::Uuid;
use axum::extract::Path;

use crate::{
    auth::api_key::AuthBusiness,
    db::AppState,
};
#[derive(Deserialize)]
pub struct InvoiceLineItemRequest {
    pub description: String,
    pub quantity: i32,
    pub unit_amount_cents: i64,
}

#[derive(Deserialize)]
pub struct CreateInvoiceRequest {
    pub customer_id: Uuid,
    pub due_date: NaiveDateTime,
    pub line_items: Vec<InvoiceLineItemRequest>,
}
pub async fn create_invoice(
    State(state ): State<AppState>,
    auth: AuthBusiness,
    Json(payload): Json<CreateInvoiceRequest>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
        let total_cents: i64 = payload
        .line_items
        .iter()
        .map(|item| {
            item.quantity as i64 * item.unit_amount_cents
        })
        .sum();
    let invoice_id = Uuid::new_v4();
        sqlx::query!(
        r#"
        INSERT INTO invoices
        (
            id,
            business_id,
            customer_id,
            state,
            total_cents,
            due_date
        )
        VALUES
        (
            $1,
            $2,
            $3,
            'OPEN',
            $4,
            $5
        )
        "#,
        invoice_id,
        auth.business_id,
        payload.customer_id,
        total_cents,
        payload.due_date
    )
    .execute(&state.db)
    .await
    .map_err(|e| (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        e.to_string()
    ))?;
        for item in payload.line_items {
        sqlx::query!(
            r#"
            INSERT INTO invoice_line_items
            (
                id,
                invoice_id,
                description,
                quantity,
                unit_amount_cents
            )
            VALUES
            (
                $1,
                $2,
                $3,
                $4,
                $5
            )
            "#,
            Uuid::new_v4(),
            invoice_id,
            item.description,
            item.quantity,
            item.unit_amount_cents
        )
        .execute(&state.db)
        .await
        .map_err(|e| (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            e.to_string()
        ))?;
    }
        Ok(Json(serde_json::json!({
        "invoice_id": invoice_id,
        "total_cents": total_cents,
        "state": "OPEN"
    })))
}
pub async fn get_invoice(
    State(state): State<AppState>,
    auth: AuthBusiness,
    Path(invoice_id): Path<Uuid>,
) -> Result<Json<crate::models::invoice::Invoice>, (axum::http::StatusCode, String)> {

    let invoice = sqlx::query_as!(
        crate::models::invoice::Invoice,
        r#"
        SELECT
            id,
            business_id,
            customer_id,
            state,
            total_cents,
            due_date,
            created_at
        FROM invoices
        WHERE id = $1
          AND business_id = $2
        "#,
        invoice_id,
        auth.business_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| (
        axum::http::StatusCode::NOT_FOUND,
        e.to_string()
    ))?;

    Ok(Json(invoice))
}

use axum::extract::Query;
use std::collections::HashMap;

pub async fn list_invoices(
    State(state): State<AppState>,
    auth: AuthBusiness,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {

    let state_filter =
        params.get("state").cloned();

    let invoices = if let Some(state_value) = state_filter {

        sqlx::query_as!(
            crate::models::invoice::Invoice,
            r#"
            SELECT
                id,
                business_id,
                customer_id,
                state,
                total_cents,
                due_date,
                created_at
            FROM invoices
            WHERE business_id = $1
              AND state = $2
            ORDER BY created_at DESC
            "#,
            auth.business_id,
            state_value
        )
        .fetch_all(&state.db)
        .await

    } else {

        sqlx::query_as!(
            crate::models::invoice::Invoice,
            r#"
            SELECT
                id,
                business_id,
                customer_id,
                state,
                total_cents,
                due_date,
                created_at
            FROM invoices
            WHERE business_id = $1
            ORDER BY created_at DESC
            "#,
            auth.business_id
        )
        .fetch_all(&state.db)
        .await
    };

    let invoices = invoices.map_err(|e| (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        e.to_string()
    ))?;

    Ok(Json(serde_json::json!(invoices)))
}