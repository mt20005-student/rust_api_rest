use axum::Router;

pub mod suma;


pub fn create_routes() -> Router{
    Router::new()
        .nest("/suma", suma::routes())
}


