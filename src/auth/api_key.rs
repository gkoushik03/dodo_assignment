use axum::{
    extract::{FromRef, FromRequestParts},
    http::{request::Parts, StatusCode},
};

use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;
use async_trait::async_trait;

use crate::db::AppState;

#[derive(Clone)]
pub struct AuthBusiness {
    pub business_id: Uuid,
}

impl FromRef<AppState> for PgPool {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthBusiness
where
    PgPool: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {

        let auth_header = parts
            .headers
            .get("Authorization")
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header".to_string(),
            ))?
            .to_str()
            .map_err(|_| {
                (
                    StatusCode::UNAUTHORIZED,
                    "Invalid Authorization header".to_string(),
                )
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Expected Bearer token".to_string(),
            ))?;

        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());

        let hash =
            format!("{:x}", hasher.finalize());

        let pool = PgPool::from_ref(state);

        let row = sqlx::query!(
            r#"
            SELECT id
            FROM businesses
            WHERE api_key_hash = $1
            "#,
            hash
        )
        .fetch_optional(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                e.to_string(),
            )
        })?;

        match row {
            Some(business) => Ok(AuthBusiness {
                business_id: business.id,
            }),
            None => Err((
                StatusCode::UNAUTHORIZED,
                "Invalid API key".to_string(),
            )),
        }
    }
}