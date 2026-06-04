use axum::Json;
use serde_json::json;

use crate::auth::api_key::AuthBusiness;

pub async fn me(
    auth: AuthBusiness,
) -> Json<serde_json::Value> {

    Json(json!({
        "business_id": auth.business_id
    }))
}