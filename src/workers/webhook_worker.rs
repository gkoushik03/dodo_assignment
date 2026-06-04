use sqlx::PgPool;
use std::time::Duration;
use tokio::time::sleep;
use reqwest::Client;
extern crate serde_json;
use crate::services::webhook_signer;

pub async fn run_webhook_worker(db: PgPool) {
    let client = Client::new();

    loop {
        let mut tx = match db.begin().await {
            Ok(tx) => tx,
            Err(_) => {
                sleep(Duration::from_secs(2)).await;
                continue;
            }
        };

        let events =sqlx::query!(
            r#"SELECT id, business_id, event_type, payload, retry_count
            FROM webhook_events
            WHERE status = 'PENDING'
              AND (next_retry_at IS NULL OR next_retry_at <= NOW())
            ORDER BY created_at
            LIMIT 10
            FOR UPDATE SKIP LOCKED
            "#
        )        .fetch_all(&mut *tx)
        .await
        .unwrap_or_default();
        
        for event in events {
            let endpoint = sqlx::query!(
                r#"
                SELECT url, secret
                FROM webhook_endpoints
                WHERE business_id = $1
                LIMIT 1
                "#,
                event.business_id
            )
            .fetch_optional(&mut *tx)
            .await
            .ok()
            .flatten();

            let Some(endpoint) = endpoint else {
                continue;
            };

            let payload = serde_json::json!({
                "event": event.event_type,
                "data": event.payload
            });

            let payload_string = serde_json::to_string(&payload).unwrap();

            let signature = webhook_signer::sign_payload(
                &endpoint.secret,
                &payload_string
            );

            let result = client
                .post(&endpoint.url)
                .header("X-Webhook-Signature", signature)
                .json(&payload)
                .timeout(Duration::from_secs(3))
                .send()
                .await;

            match result {
                Ok(_) => {
                    let _ = sqlx::query!(
                        r#"
                        UPDATE webhook_events
                        SET status = 'SENT'
                        WHERE id = $1
                        "#,
                        event.id
                    )
                    .execute(&mut *tx)
                    .await;
                }

                Err(_) => {
                    let retry_count = event.retry_count.unwrap_or(0) + 1;

                    let next_retry = chrono::Utc::now()
                        + chrono::Duration::seconds(2_i64.pow(retry_count as u32));

                    let status = if retry_count >= 5 {
                        "FAILED"
                    } else {
                        "PENDING"
                    };

                    let _ = sqlx::query!(
                        r#"
                        UPDATE webhook_events
                        SET status = $1,
                            retry_count = $2,
                            next_retry_at = $3
                        WHERE id = $4
                        "#,
                        status,
                        retry_count,
                        next_retry,
                        event.id
                    )
                    .execute(&mut *tx)
                    .await;
                }
            }
        }

        let _ = tx.commit().await;

        sleep(Duration::from_secs(2)).await;
    }
}