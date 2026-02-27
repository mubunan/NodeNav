use axum::extract::State;
use sqlx::Row;
use crate::state::AppState;

pub async fn handler(
    State(state): State<AppState>
) -> String {

    let rows = sqlx::query("insert into links (name,num) values ('test','test')")
        .fetch_all(&*state.db)
        .await
        .unwrap();

    format!("{} rows", rows.len())
}

pub async fn select(
    State(state): State<AppState>
) -> String {

    let rows = sqlx::query("select * from links")
        .fetch_all(&*state.db)
        .await
        .unwrap();

    for row in rows.iter() {
        let x:String = row.get("name");
        let a:String = row.get("num");
        println!("{} : {}", x , a);
    }



    format!("{} rows", rows.len())
}