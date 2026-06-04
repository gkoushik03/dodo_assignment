use axum::{
    routing::get,
    Router,
};

use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tokio::net::TcpListener;

mod workers;
mod models;
mod api;
mod db;
mod auth;

use db::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    dotenv().ok();

    tracing_subscriber::fmt::init();

    let database_url =
        env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    let state = AppState {
        db: pool.clone(),
    };
    tokio::spawn(workers::webhook_worker::run_webhook_worker(pool.clone()));

    use axum::routing::{get, post};

    let app = Router::new()
    .route("/health", get(api::health::health))
    .route("/me", get(api::me::me))
    .route(
        "/customers",
        get(api::customers::list_customers)
            .post(api::customers::create_customer),
    )
    .route(
    "/invoices",
    get(api::invoices::list_invoices)
        .post(api::invoices::create_invoice),
    )
    .route(
        "/invoices/:id",
        get(api::invoices::get_invoice),
    )
    .route(
        "/mock-psp/pay", 
        post(api::psp::mock_psp),
    )
    .route(
    "/invoices/:id/pay",
    post(api::payments::pay_invoice),
    )
    .with_state(state);

    let listener =
        TcpListener::bind("0.0.0.0:3000").await?;

    println!("Server running on 3000");

    axum::serve(listener, app).await?;

    Ok(())
}

