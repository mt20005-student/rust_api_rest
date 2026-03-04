mod routes;
mod services;
mod models;


use axum::{Router};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};
use std::net::SocketAddr;

#[tokio::main]  
async fn main(){
    let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods(Any)
    .allow_headers(Any);

    let app = Router::new()
        .nest("/api", routes::create_routes())
        .fallback_services(ServeDir::new("static"))
        .layer(cors);
}


