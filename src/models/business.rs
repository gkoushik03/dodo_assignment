use uuid::Uuid;

#[derive(sqlx::FromRow, Debug)]
pub struct Business {
    pub id: Uuid,
    pub name: String,
    pub api_key_hash: String,
}