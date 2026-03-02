extern crate core;

use axum::{Router, routing::get};
use std::sync::Arc;
use axum::extract::State;
use axum::routing::post;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

mod db;
mod state;
mod web;

use state::AppState;
use crate::web::{get_all_index, init_table, insert_index, insert_user, login};

#[tokio::main]
async fn main() {
    // 初始化数据库和表
    let pool = db::init_db().await;
    let state = AppState {
        db: Arc::new(pool),
    };
    init_table(State(state.clone())).await;

    let cors = CorsLayer::new()
        .allow_origin(Any) // 允许任何来源（Origin）。可以替换为 `.allow_origin("https://example.com".parse::<HeaderValue>().unwrap())` 来指定特定源。
        .allow_methods(Any) // 允许任何 HTTP 方法 (GET, POST, etc.)
        .allow_headers(Any); // 允许任何请求头
    let app = Router::new()
        .route("/insert_user", post(insert_user))
        .route("/insert_index", post(insert_index))
        .route("/select_index",get(get_all_index))
        .route("/login",post(login))
        .with_state(state) // 注册状态z
        .nest_service("/", ServeDir::new("./static"))
        .nest_service("/register",ServeFile::new("./static/register.html"))
        .nest_service("/node",ServeFile::new("./static/node.html"))
        .layer(cors);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3017").await.unwrap();

    axum::serve(listener, app).await.unwrap();

}