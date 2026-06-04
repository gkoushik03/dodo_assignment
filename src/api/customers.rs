use axum::{
    extract::{Path, State},
    Json,
};

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::{
    auth::api_key::AuthBusiness,
    db::AppState,
};

#[derive(Deserialize)]
pub struct CreateCustomerRequest {
    pub name: String,
    pub email: String,
}
pub async fn create_customer(
    State(state): State<AppState>,
    auth: AuthBusiness,
    Json(payload): Json<CreateCustomerRequest>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {

    let customer_id = Uuid::new_v4();

    sqlx::query!(
        r#"
        INSERT INTO customers
        (
            id,
            business_id,
            name,
            email
        )
        VALUES
        (
            $1,
            $2,
            $3,
            $4
        )
        "#,
        customer_id,
        auth.business_id,
        payload.name,
        payload.email
    )
    .execute(&state.db)
    .await
    .map_err(|e| (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        e.to_string()
    ))?;

    Ok(Json(serde_json::json!({
        "id": customer_id
    })))
}

pub async fn list_customers(
    State(state): State<AppState>,
    auth: AuthBusiness,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {

    let customers = sqlx::query_as!(
        crate::models::customer::Customer,
        r#"
        SELECT
            id,
            business_id,
            name,
            email,
            created_at
        FROM customers
        WHERE business_id = $1
        ORDER BY created_at DESC
        "#,
        auth.business_id
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        e.to_string()
    ))?;

    Ok(Json(serde_json::json!(customers)))
}