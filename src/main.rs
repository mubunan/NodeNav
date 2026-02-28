extern crate core;

use axum::{Router, routing::get};
use std::sync::Arc;
use axum::extract::State;
use axum::routing::post;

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


    let app = Router::new()
        .route("/insert_user", post(insert_user))
        .route("/insert_index", post(insert_index))
        .route("/select_index",get(get_all_index))
        .route("/login",post(login))
        .with_state(state);   // 注册状态
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3017").await.unwrap();

    axum::serve(listener, app).await.unwrap();

}