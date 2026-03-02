use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use jsonwebtoken::{decode, DecodingKey, Validation};
use axum::http::{HeaderMap, StatusCode};
use sqlx::Row;
use crate::state::AppState;
use serde::Deserialize;
use serde::Serialize;
use axum::{extract::State, Json};
use jsonwebtoken::{encode, EncodingKey, Header};
use axum::{
    response::{Html, IntoResponse},
};
use headers::Authorization;
use headers::authorization::Bearer;
use regex::Regex;

pub async fn init_table(State(state): State<AppState>) {
    let rows = sqlx::query("create table if not exists user (id INTEGER PRIMARY KEY AUTOINCREMENT,name TEXT NOT NULL UNIQUE, password TEXT not null)")
        .fetch_all(&*state.db)
        .await
        .unwrap();

    let indexes = sqlx::query("create table if not exists name_index(id INTEGER PRIMARY KEY AUTOINCREMENT,ico TEXT,web_name TEXT,web_note TEXT,web_link TEXT,title_one TEXT,title_two TEXT,user_id INTEGER)")
        .fetch_all(&*state.db)
        .await
        .unwrap();
}

// 接受前端数据进行序列化
#[derive(Deserialize)]
pub struct InsertUser {
    pub name: String,
    pub password: String,
}
pub async fn insert_user(State(state): State<AppState>, Json(payload): Json<InsertUser>, ) -> Result<String, StatusCode> {

    let result = sqlx::query("INSERT INTO user (name, password) VALUES (?, ?)")
        .bind(payload.name.clone())
        .bind(payload.password)
        .execute(&*state.db)
        .await;

    match result {
        Ok(_) => Ok(format!("user inserted {}", payload.name)),
        Err(_) => Err(StatusCode::CONFLICT),
    }

}

#[derive(Deserialize)]
pub struct InsertIndex {
    pub web_name: String,
    pub web_note: String,
    pub web_link: String,
    pub title_one: String,
    pub title_two: String,
}
pub async fn insert_index(State(state): State<AppState>,headers: HeaderMap, Json(payload): Json<InsertIndex>, ) -> String {

    // 正则匹配协议 + 域名（可选端口）
    let re = Regex::new(r"^(https?://[^/]+)").unwrap();
    let link_ico : String;
    if let Some(caps) = re.captures(&payload.web_link) {
        let base = &caps[1];
        let favicon = format!("{}/data1.ico", base);
        link_ico = favicon
    } else {
        link_ico = "http://127.0.0.1:3017/ico/data1.ico".to_string()
    }

    // 1️⃣ 获取 Authorization 头
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED).expect("Authorization header not found");

    // 2️⃣ 去掉 "Bearer "
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED).expect("token处理错误");

    // 3️⃣ 解析 JWT
    let claims = decode_token(token).expect("解析处理错误");

    let user_id = claims.user_id;


    sqlx::query(
        r#"
        INSERT INTO name_index
        (ico, web_name, web_note, web_link, title_one, title_two, user_id)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#
    )
        .bind(link_ico)
        .bind(payload.web_name)
        .bind(payload.web_note)
        .bind(payload.web_link.clone())
        .bind(payload.title_one)
        .bind(payload.title_two)
        .bind(user_id)
        .execute(&*state.db)
        .await
        .unwrap();
    let res = format!("用户{}添加了新的网页链接{}",user_id,payload.web_link).to_string();
    return  res
}



// 将需要渲染的数据返回给后端
#[derive(Serialize, sqlx::FromRow)]
pub struct IndexData {
    pub id: i64,
    pub ico: Option<String>,
    pub web_name: Option<String>,
    pub web_note: Option<String>,
    pub web_link: Option<String>,
    pub title_one: Option<String>,
    pub title_two: Option<String>,
    pub user_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub exp: usize,
}

// token验证
const SECRET: &[u8] = b"os2wie@*#L";
pub fn decode_token(token: &str) -> Result<Claims, StatusCode> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(SECRET),
        &Validation::default(),
    )
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(token_data.claims)
}
//  查询全部的数据
pub async fn get_all_index(State(state): State<AppState>, headers: HeaderMap, ) -> Result<Json<Vec<IndexData>>, StatusCode> {
    println!("获取用户的数据");
    // 1️⃣ 获取 Authorization 头
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // 2️⃣ 去掉 "Bearer "
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // 3️⃣ 解析 JWT
    let claims = decode_token(token)?;

    let user_id = claims.user_id;

    println!("用户id : {}",user_id);
    // 4️⃣ 查询数据库
    let rows = sqlx::query_as::<_, IndexData>(
        "SELECT id, ico, web_name, web_note, web_link, title_one, title_two, user_id
         FROM name_index
         WHERE user_id = ?"
    )
        .bind(user_id)
        .fetch_all(&*state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(rows))
}

// 实现登录
#[derive(Deserialize)]
pub struct LoginUser {
    pub name: String,
    pub password: String,
}

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub password: String, // 建议以后改成 bcrypt
}
pub async fn login(State(state): State<AppState>, Json(payload): Json<LoginUser>, ) -> Result<Json<serde_json::Value>, StatusCode> {

    // 1️⃣ 查询用户
    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, password FROM user WHERE name = ?"
    )
        .bind(&payload.name)
        .fetch_optional(&*state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 2️⃣ 验证密码
    if let Some(user) = user {
        if user.password == payload.password {

            // 3️⃣ 生成 token
            let expiration = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() + 3600; // 1小时有效

            let claims = Claims {
                user_id: user.id,
                exp: expiration as usize,
            };

            let token = encode(
                &Header::default(),
                &claims,
                &EncodingKey::from_secret(SECRET)
            )
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            // 4️⃣ 返回 token
            return Ok(Json(serde_json::json!({
                "token": token
            })));
        }
    }

    // 用户不存在或密码错误
    Err(StatusCode::UNAUTHORIZED)
}

