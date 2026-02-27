use axum::{Router, routing::get};
use std::sync::Arc;

mod db;
mod state;
mod web;

use state::AppState;
use crate::web::{handler, select};

#[tokio::main]
async fn main() {

    let pool = db::init_db().await;

    let state = AppState {
        db: Arc::new(pool),
    };

    let app = Router::new()
        .route("/", get(handler))
        .route("/select", get(select))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3017").await.unwrap();

    axum::serve(listener, app).await.unwrap();

}