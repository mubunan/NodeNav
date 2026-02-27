use axum::{Router, routing::get};
use std::sync::Arc;
use axum::extract::State;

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

    let result = select(State(state.clone())).await;   // 克隆只加计数

    let app = Router::new()
        .route("/", get(handler))
        .route("/select", get(select))
        .with_state(state);   // 注册状态
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3017").await.unwrap();

    axum::serve(listener, app).await.unwrap();

}