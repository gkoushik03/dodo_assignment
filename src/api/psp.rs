use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct PSPRequest {
    pub card_token: String,
}
#[derive(Serialize)]
pub struct PSPResponse {
    pub status: String,
    pub psp_ref: Option<String>,
    pub code: Option<String>,
}
pub async fn mock_psp(
    Json(req): Json<PSPRequest>,
) -> Json<PSPResponse> {

    match req.card_token.as_str() {

        "tok_success" => {

            tokio::time::sleep(
                std::time::Duration::from_millis(100)
            ).await;

            Json(PSPResponse {
                status: "succeeded".to_string(),
                psp_ref: Some(uuid::Uuid::new_v4().to_string()),
                code: None,
            })
        }

        "tok_insufficient_funds" => {

            tokio::time::sleep(
                std::time::Duration::from_millis(100)
            ).await;

            Json(PSPResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some(
                    "insufficient_funds".to_string()
                ),
            })
        }

        "tok_card_declined" => {

            tokio::time::sleep(
                std::time::Duration::from_millis(100)
            ).await;

            Json(PSPResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some(
                    "card_declined".to_string()
                ),
            })
        }

        "tok_timeout" => {

            tokio::time::sleep(
                std::time::Duration::from_secs(30)
            ).await;

            Json(PSPResponse {
                status: "succeeded".to_string(),
                psp_ref: Some(uuid::Uuid::new_v4().to_string()),
                code: None,
            })
        }

        _ => {

            Json(PSPResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some(
                    "card_declined".to_string()
                ),
            })
        }
    }
}