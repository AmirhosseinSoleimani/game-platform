use axum::{routing::get, Router};


#[tokio::main]

async fn main() {
    let app = Router::new()
        .route("/users", get(get_users));

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    ).await.unwrap();
    
    axum::serve(listener, app).await.unwrap();
}


async fn get_users() -> &'static str {
    "User Management API"
}