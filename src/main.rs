use std::env;

use dotenv::dotenv;
use tokio::net::TcpListener;

pub mod handlers;

pub mod routes;
use routes::create_routes;

#[tokio::main]
async fn main() {
    dotenv().ok();

    //Routes
    let route = create_routes();

    let port = env::var("PORT").unwrap_or(String::from("7878"));
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await.unwrap();

    axum::serve(listener, route).await.unwrap();
}
