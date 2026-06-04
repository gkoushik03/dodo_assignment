use axum::{
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;
use uuid::Uuid;

#[derive(Deserialize)]
struct PayRequest {
    card_token: String,
}

#[derive(Serialize)]
struct PayResponse {
    status: String,
    psp_ref: Option<String>,
    code: Option<String>,
}

async fn pay(Json(req): Json<PayRequest>) -> Json<PayResponse> {
    match req.card_token.as_str() {

        "tok_success" => {
            sleep(Duration::from_millis(100)).await;

            Json(PayResponse {
                status: "succeeded".to_string(),
                psp_ref: Some(Uuid::new_v4().to_string()),
                code: None,
            })
        }

        "tok_insufficient_funds" => {
            sleep(Duration::from_millis(100)).await;

            Json(PayResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some("insufficient_funds".to_string()),
            })
        }

        "tok_card_declined" => {
            sleep(Duration::from_millis(100)).await;

            Json(PayResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some("card_declined".to_string()),
            })
        }

        "tok_timeout" => {
            sleep(Duration::from_secs(30)).await;

            Json(PayResponse {
                status: "succeeded".to_string(),
                psp_ref: Some(Uuid::new_v4().to_string()),
                code: None,
            })
        }

        "tok_network_error" => {
            panic!("simulated network crash");
        }

        _ => {
            Json(PayResponse {
                status: "failed".to_string(),
                psp_ref: None,
                code: Some("unknown_token".to_string()),
            })
        }
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/mock-psp/pay", post(pay));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Mock PSP running on 3000");

    axum::serve(listener, app).await.unwrap();
}